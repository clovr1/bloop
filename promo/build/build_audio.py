import numpy as np, soundfile as sf, soxr, json, glob, os
SP='/tmp/claude-0/-home-user/cf735013-8310-5bbe-90d6-d50af19ec53a/scratchpad'
OUT=SP+'/hfp/bloop/assets/'
SR=44100
START=17.69182; DUR=27.71208
song,r=sf.read(SP+'/ad/song/song.wav',dtype='float32',always_2d=True)
a=int(round(START*SR)); mus=song[a:a+int(DUR*SR)].copy()
fi=int(.02*SR); mus[:fi]*=np.linspace(0,1,fi)[:,None]
fo=int(.7*SR); mus[-fo:]*=(.5+.5*np.cos(np.linspace(0,np.pi,fo)))[:,None]
mus=mus/np.abs(mus).max()*.9
sf.write(OUT+'music_raw.wav',mus,SR,subtype='PCM_16')
PEAKED={'whoosh_deep','whoosh_short','riser'}
meta={}
src={n:SP+'/ad/ov/%s.wav'%n for n in ['click_soft','click_btn','impact','key_a','key_b','notif','riser','whoosh_deep','whoosh_short']}
for n in ['notify','bubble','play','status_wifi_on','status_bluetooth_on','battery_charging','skip']:
    src['app_'+n]='/home/user/island-native-m9/source/assets/sounds/%s.wav'%n
for n,p in src.items():
    x,r=sf.read(p,dtype='float32',always_2d=True)
    if r!=SR: x=soxr.resample(x,r,SR)
    if x.shape[1]==1: x=np.repeat(x,2,1)
    m=np.abs(x).max(1); x=x/m.max()*.7
    m=np.abs(x).max(1)
    if n in PEAKED: pk=int(np.argmax(m)); st=0
    else:
        on=int(np.argmax(m>.12*m.max())); st=max(on-int(.003*SR),0); pk=on-st   # onset 3 ms into the file
    x=x[st:]
    meta[n]={'pk':pk/SR,'len':len(x)/SR,'peaked':n in PEAKED}
    sf.write(OUT+'sfx/%s.wav'%n,x,SR,subtype='PCM_16')
json.dump(meta,open(SP+'/hfp/sfx_meta.json','w'),indent=1)
print({k:(round(v['pk'],3),round(v['len'],2)) for k,v in meta.items()})
