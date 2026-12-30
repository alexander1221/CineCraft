"""Запуск из корня репозитория после cargo build --release --workspace --locked."""
import itertools
import json
from pathlib import Path
import statistics
import subprocess

source = Path(__file__).with_suffix('.rs')
binary = Path('target/kernel.exe')
subprocess.run(['rustc', '--edition=2021', '-O', str(source), '-L', 'dependency=target/release/deps',
                '--extern', 'cinecraft_core=target/release/libcinecraft_core.rlib', '-o', str(binary)], check=True)
with open('kernel.jsonl', 'w') as stream:
    for series, n, graph, layout in itertools.product(range(1, 4), [1, 2, 4, 8, 16],
            ['bare', 'flat', 'deep'], ['spread', 'overlap', 'behind']):
        times = list(map(int, subprocess.check_output([binary, str(n), graph, layout]).splitlines()))
        assert len(times) == 35
        print(json.dumps(dict(series=series, n=n, graph=graph, layout=layout, ns=times,
                              median=statistics.median(times[5:]), p95=sorted(times[5:])[28])), file=stream, flush=True)
