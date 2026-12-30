"""G13. Запуск из корня с соседней сборкой foundation."""
import os
import json, tempfile, subprocess, pathlib

def execute(gen, api, root, calls):
    folder = 'target/release' if gen else os.environ.get('FOUNDATION_BIN', '../foundation/target/debug')
    exe = pathlib.Path(folder) / ('cinecraft-'+api+('.exe' if os.name == 'nt' else ''))
    m = api == 'mcp'
    def request(i, op, args):
        return dict(jsonrpc='2.0', id=i, method=op, params=args)
    lines = [request(1,'initialize',dict(protocolVersion='2025-11-25',capabilities={},clientInfo=dict(name='compat',version='1'))),
             dict(jsonrpc='2.0',method='notifications/initialized')] if m else []
    for i,(op,args) in enumerate(calls,2):
        lines.append(request(i,'tools/call',dict(name=op,arguments=args)) if m else dict(op=op,args=args))
    p=subprocess.run([exe,'--root',root]+(['--scene-core'] if gen else []),
        input=''.join(json.dumps(v)+'\n' for v in lines),capture_output=True,encoding='utf8',timeout=10)
    out=list(map(json.loads,p.stdout.splitlines()))[int(m):]
    assert len(out)==len(calls),p.stderr
    return [not v['result'].get('isError',False) if m else 'result' in v for v in out]

def file(op,name):
    return op,dict(file=name+'.cinecraft')

for api,other in [('cli','mcp'),('mcp','cli')]:
    for limit in [False,True]:
        with tempfile.TemporaryDirectory(prefix='План ') as d:
            root=pathlib.Path(d)
            scene=dict(version=1,camera=dict(id='é',position_m=[0,0,0],sensor_mm=[36,20.25],focal_mm=18),
                       cube=dict(id='e\u0301',center_m=[0,0,-2.5],side_m=1))
            def encode():
                return json.dumps(scene,ensure_ascii=False,separators=(',',':')).encode()
            if limit:
                scene['cube']['id']+='a'*(65536-len(encode()))
            source=encode()
            (root/'a.cinecraft').write_bytes(source)
            for gen,name in [(0,'old'),(1,'new')]:
                assert execute(gen,api,root,[file('open','a'),file('save',name)])==[True,True]
                data=(root/(name+'.cinecraft')).read_bytes()
                assert json.loads(data)==scene
                assert (len(data)<=65536)==bool(gen or not limit)
                for reader in [0,1]:
                    assert execute(reader,other,root,[file('open',name)])==[bool(gen or not limit)]
                print(api,len(source),name,len(data))
            steps=[file('open','a'),('add_group',dict(id='G',parent_id=None)),file('save','v2'),('undo',{}),file('save','back')]
            assert execute(1,api,root,steps)==[True]*5
            assert execute(1,other,root,[file('open','v2')])==[True]
            assert execute(0,other,root,[file('open','v2'),file('open','back')])==[False,True]
            assert json.loads((root/'back.cinecraft').read_bytes())==scene
            assert (root/'a.cinecraft').read_bytes()==source
