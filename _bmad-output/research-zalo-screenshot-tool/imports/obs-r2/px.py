import sys
from PIL import Image
b=Image.open(sys.argv[1]).convert('RGB')
for s in sys.argv[2:]:
    x,y=map(int,s.split(',')); print(s,'#%02X%02X%02X'%b.getpixel((x,y)))
