"""Join the logs of a run of edit.lua into the timings on lsg/Live-Web-View-Prototype. Usage: stats.py <run folder>"""
import json,sys,statistics as st
d=sys.argv[1]
typed={}
for l in open(d+'/nvim.jsonl'):
    e=json.loads(l)
    if e['event']=='typed': typed[e['version']]=e['ms']
ch={};dr={}
for l in open(d+'/proxy.jsonl'):
    e=json.loads(l)
    if e['event']=='change': ch[e['version']]=e
    if e['event']=='drawn': dr.setdefault(e['version'],e)
def q(xs):
    xs=sorted(xs); return {'n':len(xs),'median':round(st.median(xs),1),'p95':round(xs[int(round((len(xs)-1)*.95))],1),'max':round(xs[-1],1)}
rows=[(v,typed[v],ch[v],dr[v]) for v in typed if v in ch and v in dr]
print(json.dumps({
 'keystroke_to_proxy_ms':q([c['proxy_received_ms']-t for v,t,c,x in rows]),
 'render_ms':q([c['render_us']/1000 for v,t,c,x in rows]),
 'proxy_to_browser_ms':q([x['browser_received_ms']-c['proxy_sent_ms'] for v,t,c,x in rows]),
 'browser_draw_ms':q([x['drawn_ms']-x['browser_received_ms'] for v,t,c,x in rows]),
 'keystroke_to_drawn_ms':q([x['drawn_ms']-t for v,t,c,x in rows]),
 'event_bytes':rows[0][2]['bytes'] if rows else None,
 'missing':len(typed)-len(rows)},indent=1))
