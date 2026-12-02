"""TK-827: compact print of mech_stop / mech_hold (srv: python3 show.py [stop|hold] [filters as sql])."""
import sqlite3, sys
c = sqlite3.connect("/data/p42-tk827/tk827.sqlite")
what = sys.argv[1] if len(sys.argv) > 1 else "stop"
flt = sys.argv[2] if len(sys.argv) > 2 else "1"
if what == "stop":
    q = f"select sett,period,grid,win,band,obs,days,share_act,share_shift,diff,ci_lo,ci_hi from mech_stop where {flt} order by sett,grid,win,period,band"
    for r in c.execute(q):
        print(f"{r[0]:4} {r[1]} {r[2]:6} {r[3]:4} {r[4]:14} n={r[5]:4} d={r[6]:3} act={r[7]*100:5.1f} sh={r[8]*100:5.1f} diff={r[9]*100:+5.1f} [{r[10]*100:+5.1f};{r[11]*100:+5.1f}]")
elif what == "hold":
    q = f"select sett,period,grid,x_pct,t_min,cross_act,cross_shift_per_grid,days,ret_act,ret_shift,diff,ci_lo,ci_hi from mech_hold where {flt} order by sett,grid,period,x_pct,t_min"
    for r in c.execute(q):
        print(f"{r[0]:4} {r[1]} {r[2]:6} x={r[3]:.1f} T={r[4]:2} n={r[5]:5} nsh={r[6]:7.1f} d={r[7]:3} act={r[8]*100:5.1f} sh={r[9]*100:5.1f} diff={r[10]*100:+5.1f} [{r[11]*100:+5.1f};{r[12]*100:+5.1f}]")
if what == "stall":
    q = f"select sett,period,grid,y_pct,approach_act,approach_shift_per_grid,days,stall_act,stall_shift,diff,ci_lo,ci_hi from mech_stall where {flt} order by sett,grid,period,y_pct"
    for r in c.execute(q):
        print(f"{r[0]:4} {r[1]} {r[2]:6} y={r[3]:.1f} n={r[4]:5} nsh={r[5]:7.1f} d={r[6]:3} act={r[7]*100:5.1f} sh={r[8]*100:5.1f} diff={r[9]*100:+5.1f} [{r[10]*100:+5.1f};{r[11]*100:+5.1f}]")
