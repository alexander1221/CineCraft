"""SPEC-002. Независимые численные пробы по oracle.md, только stdlib."""
import os
import json, math, subprocess, tempfile, traceback, sys
from pathlib import Path
from decimal import Decimal as D, getcontext
from contextlib import contextmanager
getcontext().prec = 70
axes = range(3)

def pose(t=(0,0,0), q=(0,0,0,1), s=1):
    return dict(translation_m=list(t), rotation_xyzw=list(q), scale=s)

def node(id, parent=None, transform=None, cube=False):
    return dict(id=id, parent_id=parent, transform=transform or pose(),
                **(dict(kind="cube", side_m=1) if cube else dict(kind="group")))

@contextmanager
def session(api, nodes):
    with tempfile.TemporaryDirectory(dir=".") as name:
        root = Path(name).resolve()
        scene = dict(version=2, nodes=nodes, camera=dict(id="camera-1",
            position_m=[0,0,0], sensor_mm=[36,20.25], focal_mm=18))
        (root/"in.cinecraft").write_text(json.dumps(scene))
        exe = f"target/release/cinecraft-{api}" + (".exe" if os.name == "nt" else "")
        with subprocess.Popen([exe,"--root",str(root),"--scene-core"],
                stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True,encoding="utf8") as p:
            count = failures = 0
            def send(obj):
                p.stdin.write(json.dumps(obj)+"\n")
                p.stdin.flush()
            def rpc(method,params):
                nonlocal count
                count += 1
                send(dict(jsonrpc="2.0",method=method,params=params,id=count))
                reply = json.loads(p.stdout.readline())
                assert reply.get("id")==count and "result" in reply, reply
                return reply["result"]
            if api=="mcp":
                rpc("initialize",dict(protocolVersion="2025-06-18",capabilities={},
                                      clientInfo=dict(name="numeric",version="1")))
                send(dict(jsonrpc="2.0",method="notifications/initialized"))
            def call(op, reject=False, **args):
                nonlocal failures
                if api=="cli":
                    send(dict(op=op,args=args))
                    reply = json.loads(p.stdout.readline())
                    error = "error" in reply
                    result = reply["error" if error else "result"]
                else:
                    reply = rpc("tools/call",dict(name=op,arguments=args))
                    error = reply.get("isError",False)
                    result = json.loads(reply["content"][0]["text"])
                assert error==reject, (op,args,str(result)[:300])
                if error:
                    failures += 1
                    assert (result["code"],result["field"])==("validation","transform"),result
                return result
            try:
                call("open", file="in.cinecraft")
                yield call
            finally:
                p.stdin.close()
            assert p.wait(timeout=10)==int(api=="cli" and failures>0)

def affine(t):
    x,y,z,w = map(D,t["rotation_xyzw"])
    v = x,y,z
    cross = ((0,-z,y),(z,0,-x),(-y,x,0))
    r = x*x+y*y+z*z
    f = D(t["scale"])/(w*w+r)
    return [[f*((w*w-r)*(i==j)+2*v[i]*v[j]+2*w*cross[i][j]) for j in axes]
            +[D(t["translation_m"][i])] for i in axes]

def compose(a,b):
    return [[sum(a[i][k]*b[k][j] for k in axes)+(a[i][3] if j==3 else 0)
             for j in range(4)] for i in axes]

def points(a):
    return [row[3]+d for dcol in (3,0,1,2) for row in a
            for d in [row[dcol] if dcol!=3 else 0]]

def diff(a,b):
    return max(abs(i-j) for i,j in zip(a,b,strict=True))

def index(records):
    data = {n["id"]:n for n in records}
    assert list(data)==sorted(data) and len(data)==len(records)
    return data

def bits(t):
    return [float(x).hex() for x in t["translation_m"]+t["rotation_xyzw"]+[t["scale"]]]

def series(api, scale):
    nodes = []
    roots = {None:affine(pose())}
    for branch,sign in enumerate([1,-1]):
        parent = None
        m = roots[None]
        for i in range(14):
            q = [0,0,0,0.8]
            q[(14*branch+i)%3 if scale=="XYZ" else 2] = sign*0.6
            s = (2,0.5)[branch] if scale=="XYZ" else scale
            t = pose((9999,-9999,0) if scale==1/1024 and i==0 else (0,0,0),q,s if i==0 else 1)
            id = "AB"[branch]+str(i)
            nodes.append(node(id,parent,t))
            m = compose(m,affine(t))
            parent = id
        roots[parent] = m
    nodes.extend([node("G","A13",pose((.25,.125,0),(0,0,.6,.8))),
                  node("L","G",pose((-9,0,0)),True),node("R","G",pose((9,0,0)),True)])
    fixed = {n["id"]:n for n in nodes if n["id"]!="G"}
    expected_scale = 2 if scale=="XYZ" else scale
    step = drift = inspect = D(0)
    with session(api,nodes) as call:
        for i in range(1002):
            parent = None if i==1001 else ("A13","B13")[i%2]
            try:
                if i:
                    snapshot = call("reparent",id="G",parent_id=parent,mode="keep_world")
                r = call("inspect")
                assert not i or r["scene"]==snapshot
                data = index(r["scene"]["nodes"])
                world = index(r["world"])
                g = data.pop("G")
                assert data==fixed and g["parent_id"]==parent and g["kind"]=="group"
                assert all(bits(n["transform"])==bits(data[k]["transform"]) for k,n in fixed.items())
                assert g["transform"]["scale"]==(expected_scale if parent is None else
                        4 if scale=="XYZ" and i%2 else 1)
                assert i or g==nodes[-3]
                group = compose(roots[parent],affine(g["transform"]))
                now = []
                for id in "GLR":
                    m = group if id=="G" else compose(group,affine(fixed[id]["transform"]))
                    wt = world[id]["transform"]
                    assert wt["scale"]==expected_scale
                    inspect = max(inspect,diff(points(m),points(affine(wt))))
                    now.extend(points(m))
                if i==0:
                    start = now
                else:
                    step = max(step,diff(now,prev))
                    drift = max(drift,diff(now,start))
                    assert step<=D("1e-9"),step
                prev = now
                if i>=1000:
                    print(api,scale,i,*[f"{a:.10E}" for a in (step,drift,inspect)],flush=True)
            except Exception:
                print("failure",api,scale,i)
                raise

def limits(api):
    tiny = 1/1024
    nodes = [node("A",transform=pose(s=tiny)),node("B",transform=pose(s=1024)),
             node("C",transform=pose((-10000,0,0))),node("G"),
             node("L","G",pose(s=2),True)]
    with session(api,nodes) as call:
        for s,parent,x,mode in [(2,"A",0,"keep_world"),(.5,"B",0,"keep_world"),
                                 (1,"C",10000,"keep_world"),(1,"B",0,"keep_local")]:
            call("set_local",id="G",transform=pose((x,0,0),s=s))
            next_scene = call("set_focal",focal_mm=22)
            call("undo")
            before = call("inspect")
            call("reparent",True,id="G",parent_id=parent,mode=mode)
            assert before==call("inspect") and next_scene==call("redo")
            call("undo")
        for parent,s in [("A",1024),("B",tiny)]:
            result = call("reparent",id="G",parent_id=parent,mode="keep_world")
            assert index(result["nodes"])["G"]["transform"]==pose(s=s)
            call("undo")
        before = call("inspect")
        for t in [pose(s=s) for s in (0,-1,math.nextafter(tiny,0),math.nextafter(1024,math.inf),[1,1,1])]+[
            pose(q=(0,0,0,w)) for w in (0,3,math.nextafter(1+2**-41,2),math.nextafter(1-2**-41,0))]+[
            pose((0,0,math.nextafter(x,2*x))) for x in (-10000.,10000.)]:
            call("set_local",True,id="L",transform=t)
            assert before==call("inspect")
        for w in (1-2**-41,1+2**-41,1+2**-43):
            t = pose(q=(0,0,0,w))
            assert bits(index(call("set_local",id="L",transform=t)["nodes"])["L"]["transform"])==bits(t)
            assert index(call("inspect")["world"])["L"]["transform"]==pose()
        call("add_cube",True,id="test",parent_id="B",transform=pose(s=2))
        call("add_cube",id="test",parent_id="B",transform=pose())
    print(api,"limits OK",flush=True)

def exact(api):
    a = pose((1,2,-5),(.5,)*4,2)
    b = pose((3,2,-5),(0,0,1,0),2)
    g = pose((1,0,0),s=.5)
    nodes = [node("A",transform=a),node("B",transform=b),node("G","A",g),
             node("L","G",pose((0,1,0)),True),node("R","G",pose((0,-1,0)),True),
             node("P","A",pose((1,2,3),(1,0,0,0),.5),True)]
    with session(api,nodes) as call:
        def verify(local=False,dx=0):
            r = call("inspect")
            data = index(r["scene"]["nodes"])
            w = index(r["world"])
            assert bits(a)==bits(w["A"]["transform"])
            assert points(affine(w["P"]["transform"]))==[7,4,-1,7,5,-1,7,4,-2,6,4,-1]
            assert w["P"]["center_px"]==[2560,-1100]
            for id,y in zip("GLR",[0,1,-1]):
                target = pose((1+dx,2-y,-5),(0,0,1,0)) if local else pose((1+dx,4,-5+y),(.5,)*4)
                assert w[id]["transform"]==target
                if y:
                    assert bits(data[id]["transform"])==bits(pose((0,y,0)))
                    assert data[id]["parent_id"]=="G"
            return data["G"]
        verify()
        call("reparent",id="G",parent_id="B",mode="keep_world")
        assert verify()==node("G","B",pose((1,-1,0),(.5,-.5,-.5,.5),.5))
        call("reparent",id="G",parent_id=None,mode="keep_world")
        assert verify()==node("G",None,pose((1,4,-5),(.5,)*4))
        call("undo")
        call("undo")
        call("reparent",id="G",parent_id="B",mode="keep_local")
        assert verify(True)==node("G","B",g)
        call("set_local",id="B",transform=pose((4,2,-5),(0,0,1,0),2))
        verify(True,1)
        for q in [(1.,0.,0.,0.),(0.,1.,0.,0.),(0.,0.,1.,0.),(0.,0.,.6,.8)]:
            for sign in [1,-1]:
                call("set_local",id="P",transform=pose(q=[sign*x for x in q]))
                r = call("inspect")
                assert bits(index(r["scene"]["nodes"])["P"]["transform"])==bits(pose(q=q))
                if sign==1:
                    previous = r
                else:
                    assert r==previous
    print(api,"exact OK",flush=True)

if __name__=="__main__":
    failed = False
    for api in sys.argv[1:] or ["cli","mcp"]:
        for case in [exact,limits,1/1024,1,1024,"XYZ"]:
            try:
                case(api) if callable(case) else series(api,case)
            except Exception:
                failed = True
                traceback.print_exc()
    sys.exit(int(failed))
