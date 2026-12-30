"""SPEC-002 G7. Запуск из корня репозитория."""
from pathlib import Path
import os, tempfile, subprocess, shutil, json, re, sys

source = Path.cwd()
probes = Path(__file__).resolve().parent
matrix = []
def add(name,file,old,new,probe="",suite=None):
    matrix.append((name,suite or default,file,[(old,new)],probe))

default="graph"
add("queued","graph","if start != nodes.len()", "if order.len() != nodes.len()")
add("cycle","graph","if start != nodes.len()", "if false")
add("zero_index","graph","self.indices.get(id).copied()", "self.indices.get(id).map(|_| 0)")
default="world"
add("scale","world","self.s * r[i]", "r[i]","M12")
add("product","world","product(self.q, unit(local.q))","product(unit(local.q), self.q)","exact")
add("normalize","world","q: canonical(q),","q: canonical(unit(q)),")
add("ray_forward","world","let rotation = [-x, -y, -z, w];","let rotation = [x, y, z, w];")
add("xor","world","cubes.iter().any(|cube| cube.hit(ray))","cubes.iter().filter(|cube| cube.hit(ray)).count() % 2 == 1","M5")
add("ray_origin","world","rotate(self.rotation, ray).map(|v| v / self.scale)",
    "std::array::from_fn(|i| rotate(self.rotation, ray)[i] / self.scale - self.center[i])","M4H6")
add("position","world","for &i in graph.order() {\n            let (node, local) = entries[i];",
    "for (pos, &i) in graph.order().iter().enumerate() { let (node, local) = (entries[i].0, entries[pos].1);","M5_index")
default="reparent"
rp="world/reparent"
add("inverse_product",rp,"product(inverse, pose.q)","product(pose.q, inverse)")
add("link_only",rp,"entries[index] = candidate[index];","entries[index].0 = candidate[index].0;")
add("clamp",rp,"pose.s / parent.s,","(pose.s / parent.s).clamp(1./1024.,1024.),",suite="lib")
add("first",rp,"in &before.poses {","in before.poses.iter().take(1) {",suite="lib")
add("origin",rp,"in PROBES {","in PROBES.into_iter().take(1) {",suite="lib")
default="history"
undo="self.cursor -= 1;"
add("evict","history","self.states.truncate(self.cursor + 1);",
    """if self.states.len() == MAX_TRANSITIONS+1 && self.cursor>0 {
        self.states.pop_front(); self.cursor-=1;
    } self.states.truncate(self.cursor + 1);""","H3")
add("redo_loss","history","let mut reserve = None;",
    "if !matches!(edit,Edit::Undo|Edit::Redo) {self.states.truncate(self.cursor+1);} let mut reserve = None;","H4")
add("undo_id","history",undo,undo+" self.reserved = Self::new(self.current().clone()).reserved;","H2")
add("delete_id","history","next.remove(id)?;","next.remove(id)?; self.reserved.remove(id);","H2")
add("reserve","history","reserve = Some(id);","self.reserved.insert(id.to_owned());reserve = Some(id);")
add("parent","history",undo,"""let prior=self.current().clone();
    self.cursor -= 1;
    if let (Snapshot::V2(old), Snapshot::V2(restored))=(prior,&mut self.states[self.cursor]) {
        for (id,r) in &mut restored.nodes {
            if !old.nodes.contains_key(id) {r.parent_id=None;}
        }
    }""","H2")
# Для чистого переноса родителя восстановить t через T^-1(T(t)).
add("inverse_undo","history",undo,undo+"""
    if let Snapshot::V2(s)=&mut self.states[self.cursor] {
        let all=s.nodes.clone();
        for r in s.nodes.values_mut(){
            if let Some(p)=r.parent_id.as_ref().and_then(|id|all.get(id)) {
                if p.local.rotation()==IDENTITY && p.local.scale()==1. {
                    let a=p.local.translation();
                    let w=p.local.point(r.local.translation());
                    r.local=Transform::new(std::array::from_fn(|i|w[i]-a[i]),r.local.rotation(),r.local.scale())?;
                }
            }
        }
    }""","H5")
matrix.append(("png","history","lib",[
    ("document: Option<Document>,","document: Option<Document>, last_png: Option<String>,"),
    ("document: None,","document: None,last_png: None,"),
    ("let publication = publish(&p, &data)?;","let publication = publish(&p, &data)?; self.last_png=Some(file.clone());"),
    ("self.document.as_mut().ok_or(AppError::State)?.edit(edit)",
     """let replay=matches!(edit,Edit::Undo|Edit::Redo);
        self.document.as_mut().ok_or(AppError::State)?.edit(edit)?;
        if replay && let Some(file)=self.last_png.clone(){let _=self.execute(Command::Render(file));}
        Ok(())""")],"M4H6"))
default="project_versions"
add("size","history","super::project::encode(&candidate)?;","")
add("id128","project/v2","let local = Transform::new","if id.len()>128{return Err(invalid(\"scene\"));} let local = Transform::new")
add("history_file","project","if data.len() > limit {",
    '''if matches!(snapshot,Snapshot::V2(_)){data.pop();data.extend_from_slice(br#","can_redo":false}"#);} if data.len() > limit {''')
add("normalize_read","project/v2","t.translation_m, t.rotation_xyzw, t.scale",
    "t.translation_m, t.rotation_xyzw.map(|x| x/t.rotation_xyzw.iter().map(|q|q*q).sum::<f64>().sqrt()), t.scale")
add("float","project","serde_json::Serializer::with_formatter(&mut data, Compact)","serde_json::Serializer::new(&mut data)")
default="scene_core"
add("redo_false","scene_core","document.can_redo()","false")
add("keep_local","scene_core","ReparentMode::KeepWorld","ReparentMode::KeepLocal","M12")
add("schema","profile","vector(4)","vector(3)")
add("projection","scene_core","node.kind == Kind::Cube","node.kind == Kind::Group")
add("redo","scene_core","Edit::Undo","Edit::Redo")

def package(suite):
    return "cinecraft-"+("adapters" if suite=="scene_core" else "app" if suite in ("history","project_versions") else "core")

def prepare(row):
    name,suite,file,edits,probe=row
    path=Path("crates")/package(suite)/"src"/(file+".rs")
    data=(source/path).read_text(encoding="utf8")
    for old,new in edits:
        assert data.count(old)==1,(name,old,data.count(old))
        data=data.replace(old,new)
    return path,data

def command(*args):
    p=subprocess.run(args,cwd=work,capture_output=True,encoding="utf8",errors="replace",timeout=180)
    return p.returncode,p.stdout+p.stderr

def run(name,suite,probe):
    cmd=["cargo","test","--locked","--offline","-p",package(suite)]
    cmd+=["--lib"] if suite=="lib" else ["--test",suite]
    code,out=command(*cmd)
    failed=re.findall(r"^test (\S+) \.\.\. FAILED",out,re.M)
    row=dict(name=name,suite=suite,command=cmd,exit=code,failed=failed,
             passed=len(re.findall(r"^test .* \.\.\. ok",out,re.M)))
    base=name=="base"
    ok=(code==0 and row["passed"]>0) if base else (code==101 and bool(failed))
    if not ok: row["output"]=out[-1800:]
    if probe:
        code,out=command("cargo","build","--offline","--locked","-p","cinecraft-adapters")
        if code:
            row["build_error"]=out[-1200:]
            ok=False
        else:
            row["checks"]={}
            for case in probe.split():
                for api in ("cli","mcp"):
                    code,out=command(sys.executable,"-B","probe.py",case,api)
                    valid=(code==0) if base else code==1 and "AssertionError" in out
                    ok=ok and valid
                    row["checks"][api+"."+case]=dict(exit=code,ok=valid,detail=out[-450:])
    row["ok"]=ok
    print(name,suite,ok,failed,flush=True)
    log.write(json.dumps(row,ensure_ascii=False)+"\n")
    log.flush()
    return ok

if __name__=="__main__":
    for entry in matrix: prepare(entry)
    print("G7",len(matrix),"mutations",flush=True)
    if "--check" in sys.argv: sys.exit()
    if sys.argv[1:]:
        if "position_world" in sys.argv:
            row=next(e for e in matrix if e[0]=="position")
            matrix.append(("position_world",*row[1:4],"M5_world"))
        matrix=[entry for entry in matrix if entry[0] in sys.argv[1:]]
        assert len(matrix)==len(sys.argv)-1
    result="mutations-rerun.jsonl" if sys.argv[1:] else "mutations.jsonl"
    os.environ.update(CARGO_PROFILE_DEV_DEBUG="0",CARGO_PROFILE_TEST_DEBUG="0")
    with tempfile.TemporaryDirectory(dir=".") as d,open(result,"w",encoding="utf8") as log:
        work=Path(d).resolve()
        os.environ.update(CARGO_TARGET_DIR=str(work/"target"),TMP=str(work),TEMP=str(work),TMPDIR=str(work))
        shutil.copytree(source/"crates",work/"crates")
        fixture=Path("specs/002-scene-core/contracts/project.md")
        (work/fixture).parent.mkdir(parents=True)
        shutil.copyfile(source/fixture,work/fixture)
        for f in ("Cargo.toml","Cargo.lock"): shutil.copyfile(source/f,work/f)
        func=(probes/"functional.py").read_text(encoding="utf8").split("fail=0")[0]
        probe=func+'''
import sys, numeric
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
case,kind=sys.argv[1:]
with tempfile.TemporaryDirectory(dir=".") as d:
 root=Path(d)/"data";root.mkdir();serial=0
 if case=="exact": numeric.exact(kind)
 else: globals()[case]()
'''
        for file,data in [("probe.py",probe),("numeric.py",(probes/"numeric.py").read_text(encoding="utf8"))]:
            (work/file).write_text(data.replace("target/release","target/debug"),encoding="utf8")
        tests=sorted(set(e[-1] for e in matrix if e[-1]))
        for i,suite in enumerate(dict.fromkeys(e[1] for e in matrix)):
            if not run("base",suite," ".join(tests) if i==0 else ""): sys.exit("baseline failed")
        failures=[]
        for entry in matrix:
            path,data=prepare(entry)
            (work/path).write_text(data,encoding="utf8")
            if not run(entry[0],entry[1],entry[-1]): failures.append(entry[0])
            shutil.copyfile(source/path,work/path)
        print("failures",failures)
        sys.exit(bool(failures))
