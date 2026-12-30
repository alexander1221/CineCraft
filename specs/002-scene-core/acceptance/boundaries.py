"""SPEC-002 SC-004, 007, 008. Сопоставление ответов двух независимых процессов."""
import os
import json
import subprocess
import tempfile
from pathlib import Path
from contextlib import ExitStack
from perf import scene, compact


def send(proc, request, read=True):
    proc.stdin.write(compact(request) + b'\n')
    proc.stdin.flush()
    if read:
        return json.loads(proc.stdout.readline())


with tempfile.TemporaryDirectory() as tmp, ExitStack() as stack:
    root = Path(tmp)
    cli, mcp = [stack.enter_context(subprocess.Popen(
        [f'target/release/cinecraft-{api}' + ('.exe' if os.name == 'nt' else ''), '--scene-core', '--root', tmp],
        stdin=subprocess.PIPE, stdout=subprocess.PIPE)) for api in ('cli', 'mcp')]
    send(mcp, dict(jsonrpc='2.0', id=0, method='initialize', params=dict(
        protocolVersion='2025-03-26', capabilities={}, clientInfo=dict(name='limits', version='1'))))
    send(mcp, dict(jsonrpc='2.0', method='notifications/initialized'), False)
    seq = 0

    def call(op, failure=False, **args):
        global seq
        seq += 1
        a = send(cli, dict(op=op, args=args))
        b = send(mcp, dict(jsonrpc='2.0', id=seq, method='tools/call',
                           params=dict(name=op, arguments=args)))
        assert b['id'] == seq
        result = b['result']
        assert ('error' in a) == result.get('isError', False) == failure
        value = a['error' if failure else 'result']
        assert value == json.loads(result['content'][0]['text']), (seq, op)
        return value

    name = 'edge.cinecraft'
    source = root / name
    valid = compact(scene(1, 'bare', 'spread'))
    for data in [valid[:-1], valid.replace(b'"version":2', b'"version":2,"version":2'),
                 valid.replace(b'-8', b'NaN'), valid.replace(b'-8', b'Infinity'),
                 valid.replace(b'-8', b'1e9999'), valid.ljust(1048577),
                 compact(scene(0, 'flat', 'behind')), compact(scene(17, 'bare', 'spread'))]:
        assert data != valid
        source.write_bytes(data)
        call('open', True, file=name)
        assert source.read_bytes() == data
    source.write_bytes(valid.ljust(1048576))
    call('open', file=name)
    for i in range(4094):
        label = f'G{i}'
        call('add_group', id=label, parent_id=None)
        if i < 4093:
            call('remove_node', id=label)
    call('remove_node', id=label)
    before = call('inspect')
    error = call('add_group', True, id='overflow', parent_id=None)
    assert (error['code'], error['field']) == ('state', 'op')
    assert before == call('inspect')
    assert label in [node['id'] for node in call('undo')['nodes']]
    call('redo')
    assert before == call('inspect')
    cli.stdin.close()
    mcp.stdin.close()
    assert cli.wait(10) == 1 and mcp.wait(10) == 0
    print(seq, 'PASS')
