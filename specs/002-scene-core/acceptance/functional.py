import os
import json,struct,zlib,tempfile,subprocess,math,traceback
from pathlib import Path
from copy import deepcopy
from contextlib import contextmanager
from functools import lru_cache

C,D='cube-1','cube-2'
Q=[0,0,.6,.8]
def T(x=0,y=0,z=0,q=[0,0,0,1],s=1):
 return dict(translation_m=[x,y,z],rotation_xyzw=q,scale=s)
Z=T(z=-2.5)
shift=T(.25,.125)
def node(i,p=None,t=T()):
 return dict(id=i,parent_id=p,transform=t,**(dict(kind='cube',side_m=1) if i in (C,D) or i.startswith('extra') else dict(kind='group')))
cam=dict(id='camera-1',position_m=[0]*3,sensor_mm=[36,20.25],focal_mm=18)
one=dict(version=1,camera=cam,cube=dict(id=C,center_m=[0,0,-2.5],side_m=1))
def doc(*nodes): return dict(version=2,camera=cam,nodes=list(nodes))
five=doc(node(D,'B',Z),node(C,'A',Z),node('A'),node('B',None,shift))
def bits(a):
 if type(a) in (float,int):return struct.pack('>d',a)
 if isinstance(a,list):return list(map(bits,a))
 if isinstance(a,dict):return {k:bits(v) for k,v in a.items()}
 return a
def eq(a,b):
 assert bits(a)==bits(b),(str(a)[:900],str(b)[:900])
@lru_cache(None)
def mask(key):
 out=bytearray()
 for j in range(360):
  for i in range(640):
   p=240<=i<400 and 100<=j<260
   q=280<=i<440 and 80<=j<240
   u,v=2*i-679,339-2*j
   hit={'P':p,'Q':q,'U':p or q,'R':max(abs(7*u+24*v),abs(7*v-24*u))<4000,'I':True,'N':False}[key]
   out.extend(bytes([255*hit])*3)
 return out
@lru_cache(None)
def png(b):
 assert b[:8]==b'\x89PNG\r\n\x1a\n'
 k=8; chunks={}
 while k<len(b):
  n,name=struct.unpack_from('>I4s',b,k)
  d=b[k+8:k+8+n]
  assert zlib.crc32(name+d)==struct.unpack_from('>I',b,k+8+n)[0]
  chunks[name]=chunks.get(name,b'')+d;k+=12+n
 assert struct.unpack('>IIBBBBB',chunks[b'IHDR'])==(640,360,8,2,0,0,0)
 assert chunks[b'IEND']==b''
 if b'sRGB' not in chunks: print('PNG metadata',list(chunks))
 data=zlib.decompress(chunks[b'IDAT']);assert len(data)==360*1921
 prev=bytearray(1920);out=bytearray()
 for j in range(360):
  k=j*1921;f=data[k];row=bytearray(data[k+1:k+1921])
  if f:
   for i,x in enumerate(row):
    a=row[i-3] if i>=3 else 0
    c=prev[i-3] if i>=3 else 0
    h=prev[i]
    if f==4:
     t=a+h-c;r=min((a,h,c),key=lambda v:abs(t-v))
    else:r=(0,a,h,(a+h)//2)[f]
    row[i]=(x+r)%256
  out+=row;prev=row
 return out
count=0
@contextmanager
def session(src=one,other=False):
 global count
 adapter=('mcp' if kind=='cli' else 'cli') if other else kind
 proc=subprocess.Popen([f'target/release/cinecraft-{adapter}' + ('.exe' if os.name == 'nt' else ''),'--root',str(root),'--scene-core'],stdin=-1,stdout=-1)
 m=adapter=='mcp';bad=False
 def send(x,read=True):
  proc.stdin.write((json.dumps(x,ensure_ascii=False)+'\n').encode());proc.stdin.flush()
  if read:return json.loads(proc.stdout.readline())
 def rpc(name,args):
  return send(dict(jsonrpc='2.0',id=count,method=name,params=args))['result']
 def call(op,args={},err=None):
  global count
  nonlocal bad
  count+=1
  if m:
   r=rpc('tools/call',dict(name=op,arguments=args));v=json.loads(r['content'][0]['text'])
   e=r.get('isError',False)
  else:
   r=send(dict(op=op,args=args));e='error' in r;v=r.get('error',r.get('result'))
  assert e==bool(err),(op,args,err,v)
  if e:
   bad=True;assert v['message'] and v['code']+'/'+v['field']==err,(op,err,v)
  return v
 try:
  if m:
   rpc('initialize',dict(protocolVersion='2025-06-18',capabilities={},clientInfo=dict(name='independent',version='1')))
   send(dict(jsonrpc='2.0',method='notifications/initialized'),False)
  if isinstance(src,str):s=json.loads((root/src).read_bytes());file=src
  else:
   s=deepcopy(src);file='input.cinecraft'
   (root/file).write_text(json.dumps(src),encoding='utf8')
  if 'nodes' in s:s['nodes'].sort(key=lambda n:n['id'])
  h=[s];i=0
  def step(op,err=None,local=None,**a):
   nonlocal i,h
   v=call(op,a,err)
   if not err:
    if op=='redo':i+=1
    elif op=='undo':i-=1
    elif op in ['set_focal','set_local','reparent','add_cube','add_group','remove_node']:
     u=deepcopy(h[i])
     if op=='set_focal':u['camera'].update(a)
     else:
      if u['version']==1:
       u.pop('cube');u.update(version=2,nodes=[node(C,None,Z)])
      ns=u['nodes'];name=a['id']
      if op.startswith('add'):
       ns.append(node(name,a['parent_id'],a.get('transform',T())));ns.sort(key=lambda n:n['id'])
      else:
       n=next(n for n in ns if n['id']==name)
       if op=='remove_node':ns.remove(n)
       elif op=='set_local':n['transform']=local or a['transform']
       else:
        n['parent_id']=a['parent_id']
        if local:n['transform']=local
      if h[i]['version']==1 and ns==[node(C,None,Z)]:u=h[i]
     if u!=h[i]:h=(h[:i+1]+[u])[-33:];i=len(h)-1
    if op in ('save','render'):
     eq(v,a if op=='save' else dict(a,width=640,height=360))
     if op=='save':eq(json.loads((root/a['file']).read_bytes()),h[i])
    else:eq(v,h[i])
   r=call('inspect')
   eq(r['scene'],h[i]);assert r['can_undo'] is (i>0) and r['can_redo'] is (i<len(h)-1)
   if 'nodes' in h[i]:
    assert 'center_px' not in r
    eq([n['id'] for n in r['world']],[n['id'] for n in h[i]['nodes']])
    return {n['id']:n for n in r['world']}
   eq(r['center_px'],[320,180])
  if src=='bad':
   pass
  if src=='input.cinecraft':
   (root/'bad.cinecraft').write_bytes(b'{')
   call('open',dict(file='bad.cinecraft'),'validation/file')
  if src is one:step('create')
  else:step('open',file=file)
  yield step
  proc.stdin.close();assert proc.wait(timeout=5)==(0 if m else int(bad))
 finally:
  if proc.poll() is None:proc.kill();proc.wait()
def render(f,key):
 global serial
 serial+=1;file=str(serial)+'.png';w=f('render',file=file)
 assert png((root/file).read_bytes())==mask(key),key
 return w
def group(f,id='A',p=None,err=None):return f('add_group',err,id=id,parent_id=p)
def loc(f,i,t,err=None,local=None):return f('set_local',err,local,id=i,transform=t)
def move(f,i,p,t=None,err=None):return f('reparent',err,t,id=i,parent_id=p,mode='keep_world' if t else 'keep_local')
def focal(f,x):return f('set_focal','validation/focal_mm' if not x else None,focal_mm=x)
def rm(f,i,bad=False):return f('remove_node','validation/id' if bad else None,id=i)
def conflict(f,i):group(f,i,None,'conflict/id')
st='state/op';vt='validation/transform';vp='validation/parent_id'
def M12():
 a=[.5]*4;b=[0,0,1,0];l=T(1,s=.5);w=T(1,4,-5,a)
 with session(doc(node(C,'A',l),node('A',None,T(1,2,-5,a,2)))) as f:
  eq(group(f,'B')[C]['transform'],w)
  loc(f,'B',T(3,2,-5,b,2))
  eq(move(f,C,'B',T(1,-1,0,[.5,-.5,-.5,.5],.5))[C]['transform'],w)
  eq(move(f,C,None,w)[C]['transform'],w)
  f('undo');f('undo')
  eq(move(f,C,'B')[C]['transform'],T(1,2,-5,b))
  f('undo');group(f,'G','A');eq(move(f,C,'G')[C]['transform'],w)
  eq(loc(f,'A',T(2,2,-5,a,2))[C]['transform'],T(2,4,-5,a))
def M3():
 with session() as f:
  group(f);loc(f,'A',T(q=Q));move(f,C,'A')
  x=loc(f,C,T(1))[C]['transform']['translation_m']
  assert max(abs(u-v) for u,v in zip(x,[7/25,24/25,0]))<=1e-14
  loc(f,C,T(.1,-0.,-2.5,[-v for v in Q],.5),local=T(.1,0,-2.5,Q,.5))
  f('save',file='a.cinecraft')
 with session('a.cinecraft',True) as f:f('save',file='b.cinecraft')
 with session('b.cinecraft') as f:f('save',file='c.cinecraft')
 for name in 'bc':eq(json.loads((root/(name+'.cinecraft')).read_bytes()),json.loads((root/'a.cinecraft').read_bytes()))
def M4H6():
 for remove in [False,True]:
  with session() as f:
   group(f);move(f,C,'A');file=str(remove)+'.cinecraft'
   f('save',file=file);snap={file:(root/file).read_bytes()}
   eq(render(f,'P')[C]['center_px'],[320,180])
   name=str(serial)+'.png';snap[name]=(root/name).read_bytes()
   loc(f,'A',shift);eq(render(f,'Q')[C]['center_px'],[352,164])
   name=str(serial)+'.png';snap[name]=(root/name).read_bytes()
   if remove:
    for name in snap:(root/name).rename(root.parent/name)
   for op in ('undo','redo'):
    eq(f(op)[C]['center_px'],[320,180] if op=='undo' else [352,164])
    if not remove and op=='undo':f('save','conflict/file',file=file)
    for name,b in snap.items():
     assert (root/name).exists()!=remove
     assert ((root.parent if remove else root)/name).read_bytes()==b
  if not remove:
   with session(file,True) as f:eq(render(f,'P')[C]['center_px'],[320,180])
 with session() as f:
  for sign in [1,-1]:
   loc(f,C,T(.25,.125,-5,[sign*x for x in Q],2),local=T(.25,.125,-5,Q,2));render(f,'R')
  for t,key in [(T(),'I'),(T(z=2),'N')]:
   loc(f,C,t);assert render(f,key)[C]['center_px'] is None
def M5():
 for order in [[0,1,2,3],[3,2,1,0],[1,3,0,2]]:
  with session(doc(*(five['nodes'][i] for i in order))) as f:
   w=render(f,'U');eq(w[C]['center_px'],[320,180]);eq(w[D]['center_px'],[352,164])
   loc(f,'B',T());v=render(f,'P');eq(v[C],w[C]);eq(v['A'],w['A']);eq(v[D]['center_px'],[320,180])
   f('undo');eq(render(f,'U'),w);rm(f,D);render(f,'P');f('undo');eq(render(f,'U'),w)
def M5_index(groups=False):
 # Родители после обоих детей по UTF-8. Порядок обхода отличается от BTreeMap.
 with session(doc(node(C,'zA',Z),node('zA'),node(D,'zB',Z),node('zB',None,shift))) as f:
  w=render(f,'U')
  eq(w[C]['center_px'],[320,180])
  eq(w[D]['center_px'],[352,164])
  if groups:
   eq(w['zA']['transform'],T())
   eq(w['zB']['transform'],shift)
def M5_world():
 M5_index(True)
def H1():
 with session() as f:
  group(f);focal(f,24);f('undo');f('undo');f('redo');focal(f,0)
  f('save',file='s.cinecraft');render(f,'P');f('redo');f('undo');focal(f,36);f('redo',st)
 with session('s.cinecraft') as f:f('undo',st)
 with session(doc(node(C,'A',T()),node('A',None,T(s=1024)),node('B',None,T(s=1/1024)))) as f:
  focal(f,24);focal(f,36);f('undo');move(f,C,'B',True,vt);f('redo');f('undo');f('undo')
def H2():
 with session(five) as f:
  rm(f,'B',True);rm(f,'camera-1',True);rm(f,D);rm(f,C,True);conflict(f,D)
  f('save',file='d.cinecraft');rm(f,'B');f('undo');f('undo');render(f,'U');f('redo');conflict(f,D);f('redo')
  for x in range(19,53):focal(f,x)
  conflict(f,D)
 with session('d.cinecraft') as f:f('add_cube',id=D,parent_id='B',transform=Z)
 with session() as f:
  a=dict(id=D,parent_id=None,transform=Z)
  f('add_cube',vp,**dict(a,parent_id=C));f('add_cube',**a);f('undo');f('add_cube','conflict/id',**a);f('redo');rm(f,C);f('undo')
def H3():
 for n in [32,33]:
  with session() as f:
   for x in range(n):focal(f,19+x)
   for op in ['undo','redo']:
    for _ in range(32):f(op)
    f(op,st)
   if n==33:
    for _ in range(31):f('undo')
    focal(f,60);f('redo',st);f('undo');f('undo');f('undo',st)
def H4():
 with session() as f:
  focal(f,24);group(f);f('undo');focal(f,24);loc(f,C,Z);focal(f,0)
  f('open',st,file='input.cinecraft');conflict(f,'A');f('redo');f('undo');focal(f,36);f('redo',st);conflict(f,'A');f('undo');f('undo')
 with session('input.cinecraft') as f:f('undo',st)
def H5():
 s=deepcopy(five);t=T(.1,0,-2.5,Q,.5);s['nodes'][0]['transform']=t
 with session(s) as f:
  move(f,D,'A');loc(f,D,T(.2,0,-2.5,Q,.5))
  for _ in range(100):f('undo');f('undo');f('redo');f('redo')
  f('undo');loc(f,D,T(.1,0,-2.5,[-x for x in Q],.5),local=t);f('redo')
 with session(five) as f:
  rm(f,D);f('undo');rm(f,'B',True);f('redo');f('undo');focal(f,24);f('redo',st);f('undo');f('undo',st)
 with session(five) as f:
  rm(f,D);focal(f,24);f('undo');focal(f,36);conflict(f,D)
def limits():
 with session() as f:
  for t in [T(s=0),T(s=-1),T(s=1025),T(s=1/2048),T(-10001),T(q=[0]*4),T(q=[0,0,0,1+2**-40])]:loc(f,C,t,vt)
  group(f,'ю'*65,None,'validation/id');group(f,'ю'*64)
  for i in range(16):group(f,str(i),str(i-1) if i else None)
  group(f,'deep','15',vp);group(f,'deep');move(f,'0','15',None,vp)
  for x in range(15):f('add_cube',id='extra'+str(x),parent_id=None,transform=Z)
  f('add_cube','validation/scene',id=D,parent_id=None,transform=Z);rm(f,'extra0');f('add_cube',id=D,parent_id=None,transform=Z)
fail=0
for kind in ['cli','mcp']:
 for case in [M12,M3,M4H6,M5,M5_world,H1,H2,H3,H4,H5,limits]:
  with tempfile.TemporaryDirectory() as d:
   root=Path(d)/'data';root.mkdir();serial=0
   try:case();print(kind,case.__name__,'PASS',count,flush=True)
   except Exception:traceback.print_exc();fail+=1
raise SystemExit(bool(fail))
