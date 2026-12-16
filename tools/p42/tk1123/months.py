"""TK-1123: month series recorded in the cards, summed by month (arithmetic, no joint run).
Sources: kb/task/TK-1024.md (base, far take, stop 10 %, both 6 % / 10 %), kb/task/TK-1055.md (sleeve p10k4, V),
kb/task/TK-975.md (I-01 leg, model A, % on equity), kb/task/TK-1110/results/stage2/stage2.csv (LAD_K0N / PORT_K0N
total rule: reversed-walk folds for 2025-08 ... 12, expanding folds for 2026-01 ... 11; fold order of the reversed
walk inferred from the two months the TK-1110 turbo-critic record names: fold 9 = 2025-10, fold 7 = 2025-12)."""
import statistics as st
base=[-2.14,-0.22,-0.01,10.46,7.16,5.22,4.28,1.36,3.58,8.48,-0.12,1.87,1.90,5.30,0.04,3.30]
ft=[-1.67,0.64,-0.07,16.32,6.95,8.01,5.52,0.80,2.29,12.15,1.06,-0.22,3.78,3.31,-0.74,2.35]
s10=[0.24,1.14,5.06,4.00,9.67,0.28,8.06,-1.19,9.41,10.90,2.94,6.14,-0.57,6.71,1.27,3.30]
b6=[2.35,1.85,4.90,13.91,9.35,7.60,9.16,0.19,8.84,11.33,-0.14,4.04,3.02,4.59,0.49,2.35]
b10=[0.37,2.24,4.95,9.86,9.35,3.57,9.16,-1.74,8.84,14.57,4.05,4.04,1.31,4.59,0.49,2.35]
i01=[1.34,7.40,4.73,0.91,-3.52-0.74,16.08,2.03,-1.73,-2.04,12.98,5.94,16.16,2.96,-1.29,12.68,-7.84]
k4=[-3.51,3.40,4.56,0.26,-0.33,8.21,4.95,0.75,0.63,3.42,2.19,-0.22,1.99,2.90,4.51,1.78]
ladrev=[4.70,1.45,6.50,-0.06,2.43]; ladexp=[0.1229,4.8397,-0.0156,7.1005,1.9874,1.4956,2.5358,1.2151,1.1595,0.9788,-0.0412]
portrev=[3.74,3.30,4.96,1.54,1.70]; portexp=[0.5237,5.2922,-0.4655,5.7787,8.6473,2.2390,8.7645,2.1577,-0.6311,-0.3353,0.1744]
lad=[b+d for b,d in zip(base,ladrev+ladexp)]; port=[b+d for b,d in zip(base,portrev+portexp)]
def r(name,x):
    print('%-34s mean %+.2f sd %.2f | >=3%%: %2d of 16 | <0: %d | worst %+.2f | Aug-Oct25 %s | 2025 >=3: %d of 5'%(name,st.mean(x),st.pstdev(x),sum(v>=3 for v in x),sum(v<0 for v in x),min(x),' '.join('%+.2f'%v for v in x[:3]),sum(v>=3 for v in x[:5])))
r('base K0N+e',base); r('far take alone x2',ft); r('stop 10 % alone',s10); r('both 6 % x2',b6); r('both 10 % x2',b10)
r('base + sleeve p10k4',[a+b for a,b in zip(base,k4)])
r('LAD picks (rev 2025 + exp 2026)',lad); r('PORT picks (rev 2025 + exp 2026)',port)
r('I-01 leg alone (A)',i01); r('base + I-01',[a+b for a,b in zip(base,i01)])
r('both 6 % + I-01',[a+b for a,b in zip(b6,i01)]); r('LAD picks + I-01',[a+b for a,b in zip(lad,i01)])
d=[a-b for a,b in zip(b6,base)]
print('both 6 %% delta: total %.2f, Aug-Oct %.2f (%.0f %%), best month %.2f (%.0f %%), last quarter %.2f (%.0f %%)'%(sum(d),sum(d[:3]),100*sum(d[:3])/sum(d),max(d),100*max(d)/sum(d),sum(d[-3:]),100*sum(d[-3:])/sum(d)))
d=ladexp
print('LAD expanding delta: total %.2f best month %.2f (%.0f %%) last quarter %.2f (%.0f %%)'%(sum(d),max(d),100*max(d)/sum(d),sum(d[-3:]),100*sum(d[-3:])/sum(d)))
