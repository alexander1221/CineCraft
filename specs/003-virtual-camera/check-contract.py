"""Static checks of the T002 documents and paper examples. No product execution."""
import json
from pathlib import Path
import re
from math import gcd, hypot, sqrt, cos, sin, radians
from jsonschema import Draft202012Validator as Validator
from mcp.types import CallToolRequest, CallToolRequestParams

if not __debug__:
    raise SystemExit("Run without -O")
root = Path(__file__).parent
doc = (root / "contracts/camera.md").read_text()
schemas = json.loads((root / "contracts/tools.json").read_text())
rows = re.findall(r"^\| (\d+) \| (\w+) \| ([^|]+?) \|", doc, re.M)
assert [n for i, n, fields in rows] == list(schemas) and len(rows) == 23
values = dict(file="take.cinecraft", camera_id="A", id="B", parent_id=None,
              transform=dict(translation_m=[0,0,-2], rotation_xyzw=[0,0,0,1], scale=1),
              mode="keep_world", sensor_mm=[36,24], focal_mm=18.5,
              position_m=[1,2,3], rotation_xyzw=[0,0,0,1], pan_deg=0, tilt_deg=-30,
              roll_deg=90, space="camera", dolly_m=2, truck_m=0, pedestal_m=0,
              target_m=[0,0,-1], up=[0,1,0])
for i, name, fields in rows:
    schema = schemas[name]
    Validator.check_schema(schema)
    v = Validator(schema)
    fields = [] if fields == '{}' else fields.split(', ')
    required = [k for k in fields if not k.endswith('?')]
    assert list(schema['properties']) == [k.rstrip('?') for k in fields]
    assert schema.get('required', []) == required
    req = {k: values[k] for k in required}
    if name == 'set_optics':
        req = {'focal_mm': 18.5}
    if name == 'render':
        req['file'] = 'a.png'
    v.validate(req)
    assert not v.is_valid(dict(req, extra=0))
    for k in req:
        assert not v.is_valid({a:b for a,b in req.items() if a != k})
for snippet in re.findall(r"~~~json\n(.*?)\n~~~", doc, re.S):
    r = json.loads(snippet)
    Validator(schemas[r.get('name',r.get('op'))]).validate(r.get('args',r.get('arguments')))
v = Validator(schemas['set_optics'])
for args in [{}, {'camera_id':'A'}, {'sensor_preset':'custom'},
             {'sensor_preset':'full_frame','sensor_mm':[36,24]},
             {'lens_mm':18,'focal_mm':18}, {'frame_ratio':[16,9],'frame_preset':'wide'}]:
    assert not v.is_valid(args)
for args in [{'sensor_preset':'custom','sensor_mm':[24,13.5]}, {'recording_mm':'open_gate'},
             {'lens_mm':18}, {'frame_ratio':[32,18]}]:
    v.validate(args)
print("23 schemas, required fields, examples and conflicts PASS")

# Independent tabulation of selection at the boundary between two snapshots.
def choice(current, target):
    return current if current in target else min(target, key=str.encode)


a, ab = ('A',), ('A','B')
assert [choice(None, seq) for seq in [ab, ab[::-1]]] == ['A','A']
# K1. B is active immediately after copy. Explicitly select A before Undo.
active = 'B'
Validator(schemas['select_camera']).validate({'camera_id':'A'})
active = 'A'
active = choice(active, a)
assert active == 'A'
active = choice(active, ab)
assert active == 'A' and 'B' in ab

# K2. Start again with B selected, then delete, Undo and Redo.
active = 'B'
for target in [a, ab, a]:
    active = choice(active, target)
    assert active == 'A'

# K3. Read the two poses from the v3 example and compare the two view requests.
file_doc = (root / "contracts/project.md").read_text()
sample = json.loads(re.search(r"~~~json\n(.*?)\n~~~", file_doc, re.S).group(1))
poses = {cam['id']:cam['position_m'] for cam in sample['cameras']}
assert choice(None, list(poses)[::-1]) == 'A'
active = 'B'
requests = [{'file':'a.png','camera_id':'A'}, {'file':'b.png'}]
for args, expected_u in zip(requests, [320,128]):
    Validator(schemas['render']).validate(args)
    eye = poses[args.get('camera_id', active)]
    assert 320 - eye[0]*320/2.5 == expected_u
assert choice('B', ab) == 'B'

# K4. Tabulate the independent constraints, keeping the other one satisfied.
for cameras, nodes, expected in [(8,1,(True,True)), (9,1,(False,True)),
                                 (2,126,(True,True)), (3,126,(True,False))]:
    assert (1<=cameras<=8, cameras+nodes<=128) == expected
reserved = set(ab) | {f"old-{k}" for k in range(4094)}
assert len(reserved) == 4096 and "new" not in reserved
print("K1-K4 selection and limit arithmetic PASS")

for x,y,a,b,expected in [(4096,2048,2,1,(True,True,True)),
                          (4096,2049,4096,2049,(True,False,True)),
                          (4097,1,4097,1,(False,True,True)),
                          (3000,3000,1,1,(True,False,True)),
                          (4097,17,241,1,(False,True,True)),
                          (640,360,1,1,(True,True,False))]:
    assert (max(x,y)<=4096, x*y<=8388608, x*b==y*a)==expected
for x,y in [(640,360),(1280,720),(513,513),(360,640),(641,359),(1195,500)]:
    g = gcd(x,y)
    assert x*(y//g) == y*(x//g) and x*y <= 8388608 and max(x,y)<=4096
assert abs(2*sin(radians(-30))+1)<1e-14 and abs(2*cos(radians(-30))-sqrt(3))<1e-14
assert hypot(2**-21,0)<2**-20<hypot(2**-19,0)
print("R1 and O1 sample arithmetic PASS")

# B-10a. Observe source tokens separately from numerical schema validation.

for name, field in [('inspect', 'size_px'), ('render', 'size_px'), ('set_optics', 'frame_ratio')]:
    for token in ['640', '640.0', '6.4e2']:
        raw = '{"' + field + '":[' + token + ',360]}'
        args = json.loads(raw)
        if name == 'render':
            args['file'] = 'example.png'
        Validator(schemas[name]).validate(args)
        lexical = json.loads(raw, parse_float=str)[field][0]
        assert isinstance(lexical, int) == (token == '640')
        request = CallToolRequest(params=CallToolRequestParams(name=name, arguments=args))
        wire = request.model_dump_json(exclude_none=True)
        sent = json.loads(wire, parse_float=str)['params']['arguments'][field][0]
        assert sent == (640 if token == '640' else '640.0')

# B-10b. Distinguish invalid components from a degenerate direction.
look = Validator(schemas['look_at'])
bad = dict(target_m=[0,0,0], up=[2,0,0])
assert [list(e.path) for e in look.iter_errors(bad)] == [['up',0]]
assert hypot(*bad['target_m']) == 0
look.validate(dict(target_m=[0,0,0], up=[0,0,0]))
for a,b in [(641,359), (4095,2048)]:
    assert gcd(a,b) == 1 and 640 // max(a,b) == 0
    assert max(a,b) <= 4096 and a*b <= 8388608
print("B-10a schema and SDK serialization, B-10b input, preview arithmetic PASS")
