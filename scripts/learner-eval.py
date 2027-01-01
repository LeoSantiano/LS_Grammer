#!/usr/bin/env python3
"""Does each first suggestion move a learner's sentence towards a human correction?

    python3 scripts/learner-eval.py <corpus dir> target/release/writiq [rules|hurt|neutral]

The directory holds dev.src and dev.ref0 to dev.ref3, one sentence per line, as in JFLEG
(https://github.com/keisks/jfleg). JFLEG is licensed CC BY-NC-SA 4.0: use it to measure, and do
not add it, or sentences from it, to this repository.
"""
import json,re,subprocess,sys,collections
D=sys.argv[1]; BIN=sys.argv[2]; show=sys.argv[3] if len(sys.argv)>3 else 'hurt'
def detok(s):
    s=s.strip(); s=re.sub(r"\s+([.,!?;:%)\]])",r"\1",s); s=re.sub(r"([(\[])\s+",r"\1",s)
    s=re.sub(r"\s+(n't|'s|'re|'ve|'ll|'d|'m)\b",r"\1",s); s=re.sub(r"(\w) '(s|re|ve|ll|d|m|t)\b",r"\1'\2",s)
    return re.sub(r"\s+"," ",s)
def tok(s): return re.findall(r"\w+(?:'\w+)?|[^\w\s]",s)
def dist(a,b):
    p=list(range(len(b)+1))
    for i,x in enumerate(a,1):
        q=[i]
        for j,y in enumerate(b,1): q.append(min(p[j]+1,q[-1]+1,p[j-1]+(x!=y)))
        p=q
    return p[-1]
src=[detok(l) for l in open(D+'/dev.src',encoding='utf8')]
refs=[[detok(l) for l in open(f'{D}/dev.ref{k}',encoding='utf8')] for k in range(4)]
text="\n\n".join(src)
r=json.loads(subprocess.run([BIN,'check','--json','-'],input=text,capture_output=True,text=True,encoding='utf8').stdout)
b=text.encode('utf-16-le'); starts=[];o=0
for s in src: starts.append(o); o+=len(s.encode('utf-16-le'))//2+2
import bisect
st=collections.defaultdict(collections.Counter); ex=[]; fixed=[[] for _ in src]
for i in r['issues']:
    if i['category']!='correctness': continue
    n=bisect.bisect_right(starts,i['start'])-1; a,e=i['start']-starts[n],i['end']-starts[n]; s=src[n]
    if not i['replacements']: st[i['rule']]['nofix']+=1; continue
    fixed[n].append((a,e,i['replacements'][0]))
    t=s[:a]+i['replacements'][0]+s[e:]
    ds=[dist(tok(t),tok(x[n]))-dist(tok(s),tok(x[n])) for x in refs]
    v='help' if min(ds)<0 else 'neutral' if min(ds)==0 else 'hurt'
    st[i['rule']][v]+=1; ex.append((v,i['rule'],i['original'],i['replacements'][:3],s[max(0,a-40):e+40],refs[0][n]))
T=collections.Counter()
for c in st.values(): T.update(c)
d0=d1=0
for n,s in enumerate(src):
    t=s
    for a,e,x in sorted(fixed[n],reverse=True): t=t[:a]+x+t[e:]
    d0+=min(dist(tok(s),tok(x[n])) for x in refs); d1+=min(dist(tok(t),tok(x[n])) for x in refs)
print('total',dict(T),'| word edits to nearest human version: before',d0,'after fix-all',d1)
if show=='rules':
    for k,c in sorted(st.items(),key=lambda x:-sum(x[1].values())): print(f'{k:45}',dict(c))
else:
    for x in ex:
        if x[0]==show: print(x[1],'|',x[2],'→',x[3],'| …'+x[4]+'… | REF',x[5][:150])
