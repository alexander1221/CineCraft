import json, statistics, csv
from pathlib import Path
mem=[json.loads(s) for s in Path('memory.jsonl').read_text().splitlines()]
tim=[json.loads(s) for s in Path('timing.jsonl').read_text().splitlines()]
assert len(mem)==72 and len(tim)==270
with open('perf-summary.csv','w',newline='') as fp:
    writer=csv.writer(fp)
    writer.writerow(['api','n','graph','layout','doc_bytes','operation','median_ms','p95_ms','worst_series_p95_ms'])
    for row in tim[:90]:
        keys=['api','n','graph','layout','doc_bytes']
        group=[r for r in tim if all(r[k]==row[k] for k in keys)]
        assert len(group)==3
        for op in row['ns']:
            values=sorted(x for r in group for x in r['ns'][op][5:])
            assert len(values)==90
            writer.writerow([row[k] for k in keys]+[op,statistics.median(values)/1e6,values[85]/1e6,max(r['median_p95_ms'][op][1] for r in group)])
for api in ['cli','mcp']:
    print(api)
    runs=[r for r in tim if r['api']==api]
    print('timing peak',max(r['peak'] for r in runs))
    for op in runs[0]['ns']:
        slow=max(runs,key=lambda r:r['median_p95_ms'][op][1])
        print(op,slow['median_p95_ms'][op],slow['series'],slow['n'],slow['graph'],slow['layout'])
    for render in [False,True]:
        group=[r for r in mem if r['api']==api and r['render']==render]
        print('render',render,'doc',group[0]['doc_bytes'],'peak',max(r['after_history']['peak'] for r in group))
        for i in [0,1,31,32,33,1000]:
            data=[r['samples'][str(i)] for r in group if r['edits']==i]
            if render: data=[d['render'] for d in data]
            print(i,statistics.median(d['rss'] for d in data),max(d['peak'] for d in data))
        def reading(r,k):
            s=r['samples'][str(k)]
            return (s['render'] if render else s)['rss']
        print('growth',[reading(r,1000)-reading(r,33) for r in group if r['edits']==1000])
