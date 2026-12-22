print("== no stop after 10 s, all / then calm+impulse")
for p in((6,52,21),(12,104,42),(20,170,70),(30,260,105)):
    h=hist(pr,*p); f=sd*h
    rep(f"MACD P {p} stop",*out(P(h))); rep(f"MACD P {p} no stop",*out(P(h),False)); rep(f"MACD T {p} no stop",*out(armed(f>0,f<=0),False)); rep(f"  calm+imp P {p} stop",*out(P(h)),CALM); rep(f"  calm+imp P {p} no stop",*out(P(h),False),CALM)
cv=np.cumsum(bu-se,1); hc=sd*hist(cv,16,64,32); rep("calm+imp CVD 16/64 P",*out(armed(hc>0,hc<prev(hc))),CALM)
print("== half way back as a maker limit + signal")
