from PIL import Image
import sys
def groups(im):
    r=[y for y in range(im.size[1]) if any(im.getpixel((x,y))>200 for x in range(im.size[0]))]; g=[]
    for y in r:
        if g and y-g[-1][-1]<=2: g[-1].append(y)
        else: g.append([y])
    out=[]
    for a in g:
        xs=[x for y in range(a[0],a[-1]+1) for x in range(im.size[0]) if im.getpixel((x,y))>200]
        out.append((a[0],a[-1],min(xs),max(xs)))
    return out
z=Image.open('obs-r2/04-hint-crop.png').convert('L'); s=Image.open(sys.argv[1]).convert('L').crop((961,22,1599,266))
print('zalo',groups(z)); print('snap',groups(s))
a=Image.open('obs-r2/04-hint-crop.png'); b=Image.open(sys.argv[1]).crop((961,22,1599,266))
o=Image.new('RGB',(638,488)); o.paste(a,(0,0)); o.paste(b,(0,244)); o.save('snapvn-s1/cmp-hint.png')
