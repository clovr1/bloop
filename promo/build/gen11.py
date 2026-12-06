import json, math, os
os.chdir('/tmp/claude-0/-home-user/cf735013-8310-5bbe-90d6-d50af19ec53a/scratchpad/hfp')
B=2.51928;P=.62982;DUR=8*B
meta=json.load(open('sfx_meta.json'))
meta['impact']['pk']=0.328
vt=lambda t: math.ceil(t*30-1e-6)/30
def beat(n,k): return n*B+k*P
EV=[]
def hit(f,t,v,trim=None): EV.append((f,vt(t),v,trim))
def peak(f,t,v,trim=None): EV.append((f,t,v,trim,'peak'))
peak('riser',beat(1,0),.45)
peak('whoosh_short',B-.53+.05,.35)                    # the smear before the drop
peak('impact',beat(1,0),.45,(1.1,.5))                # the file's real hit is 0.33 s in: its peak lands on the downbeat
hit('click_btn',beat(2,1),.8)                         # cursor click opens the player
hit('app_notify',beat(4,0)+.05,.7,(1.1,.4))           # card drops
hit('app_status_bluetooth_on',beat(5,0),.6)           # the mic pill lands
hit('app_bubble',beat(5,2),.7)                        # the orange dot pops
peak('whoosh_short',beat(7,0)-.05,.35)                # the smear cut
hit('notif',beat(7,0)+.45,.4)                         # icon lands
hit('click_btn',beat(7,1),.9)                         # CTA click
lanes=[]
def lane(s,d):
    for k,e in enumerate(lanes):
        if s>=e: lanes[k]=s+d; return 9+k
    lanes.append(s+d); return 9+len(lanes)-1
au=[]
for i,e in enumerate(sorted(EV,key=lambda e:e[1]-(meta[e[0]]['pk'] if len(e)==5 else 0))):
    f,t,v,trim=e[:4]; pk=meta[f]['pk']
    start=max(t-pk if len(e)==5 else t+1/30-pk,0)
    dur=trim[0] if trim else meta[f]['len']; dur=min(dur,DUR-start)
    fo=' data-fade-out="%s"'%trim[1] if trim else ''
    au.append('<audio id="sfx%d" class="clip" src="assets/sfx/%s.wav" data-start="%.3f" data-duration="%.3f" data-track-index="%d" data-volume="%s"%s></audio>'%(i,f,start,dur,lane(start,dur),v,fo))
body=open('body11.html').read()
au.insert(0,'<audio id="music" class="clip" src="assets/music.wav" data-start="0" data-duration="%.5f" data-track-index="8" data-volume="1" data-fade-out="0.6"></audio>'%DUR)
html=body.replace('@AUDIO@','\n'.join(au)).replace('@DUR@','%.5f'%DUR)
open('bloop11/index.html','w').write(html); import re
open('bloop11_ns/index.html','w').write(re.sub(r'<audio id="music"[^\n]*\n','',html)); print(len(au),'audio tags')
