from PIL import Image
import sys
b=Image.open(sys.argv[1]).convert('RGB'); p=b.load(); W,H=b.size
def runs(axis,const,lo,hi):
    out=[];prev=None;start=lo
    for t in range(lo,hi):
        c=p[t,const] if axis=='x' else p[const,t]
        if c!=prev:
            if prev is not None: out.append((start,t-1,prev))
            prev=c;start=t
    out.append((start,hi-1,prev)); return out
for spec in sys.argv[2:]:
    axis,const,lo,hi=spec.split(':'); print('==',spec)
    for r in runs(axis,int(const),int(lo),int(hi)):
        if r[1]-r[0]>=0: print(r)
