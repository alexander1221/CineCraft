import ctypes as c, subprocess, json, statistics, itertools, tempfile, time, sys
from pathlib import Path
from contextlib import contextmanager

class Counters(c.Structure):
    _fields_ = [('size',c.c_uint32),('faults',c.c_uint32)] + [(n,c.c_size_t) for n in 'peak rss a b c d private peak_private'.split()]

def rss(p):
    data=Counters()
    data.size=c.sizeof(data)
    if not c.windll.psapi.GetProcessMemoryInfo(c.c_void_p(int(p._handle)),c.byref(data),data.size):
        raise c.WinError()
    return dict(rss=data.rss,peak=data.peak,private=data.private)

def compact(obj):
    return json.dumps(obj,separators=(',',':')).encode()

def pose(x=0,y=0,z=0):
    return dict(translation_m=[x,y,z],rotation_xyzw=[0,0,0,1],scale=1)

def scene(n,graph,layout):
    camera=dict(id='camera-1',position_m=[0,0,0],sensor_mm=[36,20.25],focal_mm=18)
    if graph=='base':
        return dict(version=1,camera=camera,cube=dict(id='cube-1',center_m=[0,0,-2.5],side_m=1))
    nodes=[]
    deep=graph=='deep'
    for i in range(0 if graph=='bare' else 127-n):
        parent=f'group-{i:03}' if deep and 0<i<15 else None
        nodes.append(dict(kind='group',id=f'group-{i+1:03}',parent_id=parent,transform=pose()))
    for i in range(n):
        pos=pose((i%4-1.5)*1.5,(i//4-1.5)*1.5,-8) if layout=='spread' else pose(0,0,8 if layout=='behind' else -8)
        nodes.append(dict(kind='cube',id=f'cube-{i+1}',parent_id='group-015' if deep else None,transform=pos,side_m=1))
    return dict(version=2,camera=camera,nodes=nodes)

@contextmanager
def session(api,doc,profile=True):
    with tempfile.TemporaryDirectory(dir='.') as tmp:
        root=Path(tmp)
        (root/'in.cinecraft').write_bytes(compact(doc))
        with subprocess.Popen([f'target/release/cinecraft-{api}.exe','--root',tmp]+['--scene-core']*profile,stdin=subprocess.PIPE,stdout=subprocess.PIPE) as p:
            ids=itertools.count(1)
            def send(obj,notify=False):
                request=compact(obj)+b'\n'
                start=time.perf_counter_ns()
                p.stdin.write(request)
                p.stdin.flush()
                if notify: return
                raw=p.stdout.readline()
                elapsed=time.perf_counter_ns()-start
                reply=json.loads(raw)
                if 'result' not in reply: raise ValueError(reply)
                if api=='mcp': assert reply['id']==obj['id']
                return elapsed,reply['result']
            if api=='mcp':
                send(dict(jsonrpc='2.0',id=next(ids),method='initialize',params=dict(protocolVersion='2025-03-26',capabilities={},clientInfo=dict(name='bench',version='1'))))
                send(dict(jsonrpc='2.0',method='notifications/initialized'),True)
            def call(op,**args):
                if api=='mcp':
                    elapsed,r=send(dict(jsonrpc='2.0',id=next(ids),method='tools/call',params=dict(name=op,arguments=args)))
                    if r.get('isError'): raise ValueError(r)
                    r=json.loads(r['content'][0]['text'])
                else: elapsed,r=send(dict(op=op,args=args))
                if op=='render':
                    assert r['file']==args['file'] and 'warning' not in r and (root/r['file']).stat().st_size>0
                return elapsed,r
            assert call('open',file='in.cinecraft')[1]['version']==doc['version']
            yield p,call
            p.stdin.close()
            assert p.wait(timeout=10)==0

def save(**data):
    print(json.dumps(data),file=out,flush=True)

def memory():
    for series,api,graph,render,edits in itertools.product(range(1,4),['cli','mcp'],['deep'],[False,True],[0,1,31,32,33,1000]):
        doc=scene(16,graph,'behind')
        with session(api,doc) as (p,call):
            samples={}
            for i in range(edits+1):
                if i:
                    f=24 if i%2 else 18
                    assert call('set_focal',focal_mm=f)[1]['camera']['focal_mm']==f
                if i in (0,1,31,32,33,1000) or i%100==0:
                    samples[i]=rss(p)
                    if render:
                        call('render',file=f'r{i}.png')
                        samples[i]['render']=rss(p)
            count=0
            while call('inspect')[1]['can_undo']:
                call('undo')
                count+=1
                assert count<=32
            assert count==min(edits,32)
            save(series=series,api=api,graph=graph,render=render,edits=edits,snapshots=count+1,doc_bytes=len(compact(doc)),samples=samples,after_history=rss(p))
        if edits==1000: print(series,api,graph,render,flush=True)


def timing():
    for series,api,n,graph,layout in itertools.product(range(1,4),['cli','mcp'],[1,2,4,8,16],['bare','flat','deep'],['spread','overlap','behind']):
        doc=scene(n,graph,layout)
        with session(api,doc) as (p,call):
            results={key:[] for key in ['inspect','set_local','undo','redo','render']}
            target=doc['nodes'][0]
            x,y,z=target['transform']['translation_m']
            for i in range(35):
                results['inspect'].append(call('inspect')[0])
                results['render'].append(call('render',file=f'frame{i}.png')[0])
                results['set_local'].append(call('set_local',id=target['id'],transform=pose(x+.125,y,z))[0])
                for op in ('undo','redo'):
                    results[op].append(call(op)[0])
                call('undo')
            summary={k:[statistics.median(v[5:])/1e6,sorted(v[5:])[28]/1e6] for k,v in results.items()}
            save(series=series,api=api,n=n,graph=graph,layout=layout,doc_bytes=len(compact(doc)),ns=results,median_p95_ms=summary,**rss(p))
        if graph=='deep' and layout=='behind': print(series,api,n,time.ctime(),flush=True)

if __name__=='__main__':
    mode=sys.argv[1]
    with open(mode+'.jsonl','w') as out:
        {'timing':timing,'memory':memory}[mode]()
