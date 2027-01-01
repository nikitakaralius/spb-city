// материалы поверхностей для ветки LM
 vec3 f0=vec3(.03);float gz=30.,ks=0.,lm=0.;lT=abs(N.y)>.9?vec3(1,0,0):normalize(vec3(N.z,0.,-N.x));lB=cross(N,lT);vec2 u=vT;ao=mix(.2,1.,pow(clamp(vO,0.,1.),.8));vec3 Ng=N;
 vec4 gr=mt(9.,vec2(u.x,vP.y)*.25);gr.a*=smoothstep(.95,.6,abs(N.y));vec4 ns=mt(13.,vec2(u.x+vP.x*.3,vP.y+vP.z*.3)*.045);float hid=clamp(1.-vO,0.,1.),snow=uWinter*smoothstep(.5,.75,N.y)*smoothstep(.25,.6,vO);
 float mf=0.;if(m==39){float x=fract(u.x)-.5,w=smoothstep(.5,.2,fwidth(u.x));N=bp(N,vec2(x*2.6*step(abs(x),.42),0.),w);mf=.42*w*smoothstep(.46,.2,abs(x));u.x*=.24;gr.a*=.4;}
 if(m==11){ // сусальное золото: листы с чуть разным наклоном, солнце горит точкой, в щелях бурое
  vec2 g=u*vec2(1.7,1.3),i=floor(g),f=abs(fract(g)-.5);float w=smoothstep(.22,.05,px);vec2 q=vec2(h2(i),h2(i+7.3))-.5;N=bp(N,q*.075*w+(ns.rg-.5)*.05,1.);
  f0=mix(vec3(1.05,.6,.17),vec3(1.08,.72,.3),h2(i+3.)*w*.6);c=vec3(.5,.24,.05);f0*=1.-.3*w*smoothstep(.45,.495,max(f.x,f.y))-.28*gr.a*smoothstep(.0,.4,hid);kl=.32;ks=1.;gz=420.;lm=1.;wg=false;}
 else if(m==16){ // полированный гранит: зёрна шпата и слюды, зеркальный лак, потёки
  vec4 t=mt(2.,u*.66),t2=mt(2.,u*1.9+.37);float a=t.a*.62+t2.a*.38;float sp=smoothstep(.035,.008,px);c=k*mix(.95,.1+1.8*a,.45+.55*sp)*(.84+.3*ns.r);c=mix(c,vec3(.03,.025,.025),smoothstep(.3,.16,t2.a)*.7);c=mix(c,c*vec3(.55,.5,.46),gr.a*(.25+.5*hid));
  f0=vec3(.055);ks=(1.-.45*gr.a)*(1.-.35*gr.b);gz=240.;N=bp(N,t.rg,.018);}
 else if(m==37){ // дикий камень
  vec4 t=mt(2.,u*.5),t2=mt(8.,u*.22);c=k*(.25+1.05*t.a)*(.7+.6*t2.a);N=bp(N,t.rg*.7+t2.rg*1.5,1.);ao*=t2.b;c=mix(c,vec3(.07,.08,.045),smoothstep(.55,.8,ns.g+.3*hid)*.45);ks=.35;gz=18.;c=mix(c,vec3(.8,.85,.93),snow);}
 else if(m==2){ // кладка из тёсаных блоков
  bool big=k.r>.42;vec2 z=k.r>.46?vec2(2.7,1.15):big?vec2(2.1,.86):vec2(1.3,.52),q=abs(N.y)>.7?vP.xz*vec2(.8,1.2):u/z;q.x+=.5*mod(floor(q.y),2.);vec2 f=fract(q),e=min(f,1.-f)*z;float r=h2(floor(q)),w=smoothstep(.16,.03,px),j=min(e.x,e.y);
  vec4 t=mt(big?15.:2.,(u+r*7.)*(big?.4:.6)),t2=mt(2.,u*.45+r);c=k*(big?.78:.62)*(.78+.3*r)*(big?.55+.7*t.a:.35+1.2*t.a);
  float s=smoothstep(.028+px*.6,.006,j);c*=1.-.6*s*w;vec2 sl=vec2(e.x<.03?(f.x<.5?-1.:1.):0.,e.y<.03?(f.y<.5?-1.:1.):0.)*w*.55+(vec2(fract(r*17.),fract(r*31.))-.5)*.05;N=bp(N,sl+t2.rg*.5,1.);
  c=mix(c,c*vec3(.45,.43,.4),clamp(gr.a*.25+hid*.35+smoothstep(1.6,0.,vP.y)*.2*gr.b,0.,1.));c=mix(c,vec3(.05,.06,.035),smoothstep(-.9,-2.3,vP.y)*.75);ks=big?.5:.25;gz=big?60.:22.;f0=vec3(.04);c=mix(c,vec3(.8,.84,.92),uWinter*step(.6,N.y)*.8);}
 else if(m==3){ // железная кровля
  vec4 t=mt(7.,abs(N.y)>.95?vP.xz*.42:u*.42);c=k*(.5+.95*min(t.a,.62))*(.75+.5*ns.r);c=mix(c,vec3(.2,.085,.04),smoothstep(.7,.85,t.a)*.2);N=bp(N,t.rg,.7);ao*=t.b;f0=vec3(.09);ks=.55;gz=26.;c=mix(c,vec3(.86,.9,.98)*(.9+.15*ns.g),uWinter*smoothstep(.25,.5,Ng.y+(ns.r-.5)*.4));}
 else if(m==15||m==39){ // штукатурка, известняк, лепнина
  float hi=max(k.r,max(k.g,k.b)),sa=(hi-min(k.r,min(k.g,k.b)))/(hi+.001);vec4 t=mt(0.,u*.34);t.a=max(mix(.55,t.a,.3),.5);c=k*(.72+.5*t.a)*(.95+.1*ns.r);/* памятники ухожены: разводы и трещины оставлены старым домам */c=mix(c,c*c*1.5+.02,.08*sa*smoothstep(.4,.75,ns.g));
  float vt=smoothstep(.75,.35,abs(Ng.y)),d=gr.a*vt*(.04+.22*hid)+hid*.14*gr.b+smoothstep(.7,.0,vP.y)*(.08+.16*gr.b)+smoothstep(.4,.9,Ng.y)*.08*gr.b;if(m==39)d*=.45;c=mix(c,c*vec3(.42,.38,.33),clamp(d,0.,.8));
  float cr=m==39?.3:.12;N=bp(N,t.rg,.8*cr);ao*=mix(1.,t.b,.6*cr);c*=1.-mf;ks=.12;gz=14.;c=mix(c,vec3(.86,.9,.98),snow);}
 else if(m==34||m==35||m==23){ // 34 каменная ткань, 35 бронзовая ткань, 23 бронза
  float cv=1.;if(m>30){float x=u.x+(mt(13.,u*vec2(.021,.012)).b-.5)*2.6+.22*sin(u.y*2.1),fw=fwidth(x),w=smoothstep(.75,.25,fw);float a=6.2832*x,s=sin(a)+.45*sin(a*2.+u.y*.8),l=cos(a)+.9*cos(a*2.+u.y*.8);N=bp(N,vec2(-l*.42,.0),w);cv=mix(.86,.58+.42*smoothstep(-1.2,.6,s),w);}
  if(m==34){vec4 t=mt(15.,u*.2+vP.y*.13);c=k*(.72+.4*t.a);c=mix(c,c*vec3(.36,.33,.3),clamp(gr.a*.5+hid*.55+(1.-cv)*.35+.3*smoothstep(.2,.9,Ng.y)*ns.g,0.,.85));ks=.3;gz=24.;f0=vec3(.04);ao*=cv;c=mix(c,vec3(.86,.9,.98),snow);}
  else{vec4 t=mt(0.,u*.45);float p=smoothstep(.42,.8,gr.a*.5+hid*.45+(1.-cv)*.5+ns.r*.42+.22*Ng.y);N=bp(N,t.rg,.45);vec3 vd=mix(vec3(.13,.27,.215),vec3(.2,.35,.3),t.a);c=mix(k*.75,vd,p*.62)*(.7+.6*t.a);
   f0=mix(k*1.5+vec3(.05,.035,.02),vec3(.03),p*.8)*(.75+.5*ns.g);kl=.62+.3*p;ks=1.-.55*p;gz=mix(46.,12.,p);lm=1.;ao*=cv;c=mix(c,vec3(.86,.9,.98),snow);if(snow>.4)ks*=.2;}}
 else if(m==40){ // крашеная сталь корабля: листы, заклёпки, ржавые подтёки
  vec2 p=vec2(abs(N.y)>.7?vP.x:u.x,abs(N.y)>.7?vP.z:vP.y)/vec2(5.2,1.35);p.x+=.5*mod(floor(p.y),2.);vec2 f=fract(p),e=min(f,1.-f)*vec2(5.2,1.35);float r=h2(floor(p)),w=smoothstep(.09,.02,px),j=smoothstep(.03+px,.008,min(e.x,e.y)),rv=(1.-smoothstep(.018,.028,length(vec2(fract((e.x<.1?p.y*1.35:p.x*5.2)*8.)-.5,(min(e.x,e.y)-.07)*8.)*.125)))*smoothstep(.02,.006,px);
  vec4 t=mt(7.,u*.3);c=k*(.9+.09*r)*(.92+.12*ns.r);c*=1.-.24*j*w;c+=c*rv*.35;c=mix(c,vec3(.2,.075,.03),smoothstep(.5,.95,gr.a*.75+ns.g*.35+j*.12)*.55);N=bp(N,(ns.rg-.5)*.16+t.rg*.12*w,1.);f0=vec3(.05);ks=.75;gz=55.;kl=.95;c=mix(c,vec3(.86,.9,.98),snow);}
 else if(m==17){c=k*(.88+.18*ns.r);c=mix(c,c*vec3(.5,.45,.4),gr.a*.15+hid*.3);f0=k*.35+.05;ks=.8;gz=70.;kl=.85;c=mix(c,vec3(.86,.9,.98),snow);}
 else if(m==21){ // изразцы и смальта глав Спаса: спираль, грани, глазурь
  float a=fract(u.x+u.y*vK.a*2.),b=a<.33?0.:a<.66?1.:2.,g=fract(a*3.);c=b<.5?k:b<1.5?lin(vec3(.93,.92,.88)):mix(lin(vec3(.12,.42,.36)),lin(vec3(.85,.62,.16)),step(.5,fract(u.y*6.)));
  float w=smoothstep(.02,.005,fwidth(u.y)),v=fract(u.y*22.);vec2 id=vec2(floor(u.x+u.y*vK.a*2.)*3.+b,floor(u.y*22.));float r=h2(id);N=bp(N,vec2((g-.5)*.9,((.5-v)*.55+(r-.5)*.25)*w),1.);c*=(.72+.5*r*w+.14)*(1.-.45*smoothstep(.36,.49,abs(g-.5)))*(1.-.35*w*step(.88,v));
  c=mix(c,c*.5,gr.a*.3+hid*.4);f0=vec3(.06);ks=1.2;gz=130.;wg=false;}
 else if(m==22||m==27){ // кирпич: колокольни и Спас
  vec4 t=mt(6.,u/3.);c=k*(.42+1.05*t.a)*(.82+.35*ns.r);N=bp(N,t.rg,.8);ao*=t.b;float wn=1.;
  if(m==22){float wy=fract(u.y/4.2);if(wy>.92||abs(fract(u.x/3.)-.5)>.455)c=lin(vec3(.86,.82,.74))*(.8+.3*ns.g);vec2 w=vec2(abs(fract(u.x/3.)-.5)*3.,wy*4.2);if(w.x<.42&&w.y>1.1&&w.y<3.1){c=vec3(.03);ks=1.;wn=0.;N=Ng;if(w.x>.32||w.y>2.95){c=lin(vec3(.8,.66,.4));ks=0.;}}}
  c=mix(c,c*vec3(.42,.38,.35),clamp(gr.a*.5+hid*.45,0.,.8)*wn);gz=20.;c=mix(c,vec3(.85,.9,.97),snow);}
 else if(m==41){ // мозаичный герб в рамке: u и v −.5..5, рисунок по альфе
  float Q=26.,w=smoothstep(.05,.012,px/1.4);vec2 q=u*Q,i=floor(q),f=abs(fract(q)-.5),p=mix(u,(i+.5)/Q,w);float r=h2(i),r2=h2(i+5.),v=floor(vK.a*8.5),ax=abs(p.x),mx=max(ax,abs(p.y));vec3 GD=vec3(.78,.5,.1),WT=vec3(.72,.68,.56),BL=vec3(.03,.1,.28),RD=vec3(.4,.04,.03),k2=k.r>k.b?(k.g>k.r*.55?BL:WT):GD,g;
  g=k*1.05;float sh=max(ax-.3,max(p.y-.24,-p.y-.36+1.5*p.x*p.x));
  if(sh>0.){g=mix(k,WT,.55)*.9;if(length(fract(p*6.)-.5)<.24)g=k2*.8;if(p.y>.26&&p.y<.36+.05*step(.5,fract(p.x*9.))&&ax<.17)g=GD;}else if(sh>-.035)g=GD;
  else{vec2 o=p+vec2(0.,.04);float b=0.;if(v<1.)b=step(min(abs(o.x),abs(o.y)),.05);else if(v<2.)b=step(abs(o.y+ax*.9-.06),.055);else if(v<3.)b=step(.5,fract(o.y*5.+.2));else if(v<4.)b=step(0.,o.x*sign(o.y));else if(v<5.){float a=atan(o.y,o.x);b=step(length(o),.12+.05*cos(a*5.));}else b=step(max(ax-.13,abs(o.y)-.09),0.)+step(abs(ax-.1),.035)*step(abs(o.y-.1),.05);if(b>.5)g=k2;}
  if(mx>.4)g=mx>.43?GD:mod(i.x+i.y,3.)<1.?WT:BL;
  float au=step(.3,g.r-g.b)*step(.3,g.g);c=g*mix(.9,.6+.7*r,w)*(.9+.25*ns.r);N=bp(N,(vec2(r,r2)-.5)*.4*w+(ns.rg-.5)*.1,1.);float s=smoothstep(.4,.48,max(f.x,f.y))*w;c*=1.-.5*s;c=mix(c,c*.5,hid*.3);f0=mix(vec3(.05),vec3(.95,.58,.18),au);kl=1.-.55*au;ks=1.-.7*s;gz=mix(130.,60.,au);lm=au;}
 else if(m==36||m==38){ // мозаика: золотая и цветная смальта, каждый кубик чуть повёрнут; 38 — фигура с нимбом, u: ширина −1..1, высота 0..2
  float Q=m==38?23.:24.;vec2 q=u*Q,i=floor(q),f=abs(fract(q)-.5);float w=smoothstep(m==38?.06:.035,.01,px),r=h2(i),r2=h2(i+5.);vec2 e=(i+.5)/Q;vec3 GD=vec3(.75,.47,.1),BL=vec3(.03,.11,.27),TQ=vec3(.05,.27,.25);
  if(m==38){float ax=abs(e.x),y=e.y;vec3 bg=y<.16?TQ:GD;float bw=mix(.52,.3,smoothstep(.1,1.35,y))+.05*sin(y*5.),hd=length((e-vec2(0.,1.62))*vec2(1.15,.9)),ha=length(e-vec2(0.,1.62));vec3 rb=e.x*.8+y*.28>.26+.05*sin(y*9.)?k:mix(k.bgr,vec3(.62,.55,.45),.35);
   rb*=.62+.55*smoothstep(-.3,.6,sin(e.x*30.+y*3.+sin(y*4.)));k=bg;if(ax>.84||y>1.93&&ax<.84||y<.06)k=mod(floor(e.x*6.)+floor(y*6.),2.)<.5?BL:vec3(.5,.08,.05);if(ha<.33)k=ha>.29?vec3(.45,.07,.04):vec3(.95,.66,.2);if(y<1.42&&y>.08&&ax<bw)k=rb;if(y>1.3&&y<1.42&&ax<.12)k=vec3(.55,.36,.22);
   if(hd<.19)k=e.y>1.70-.25*ax?vec3(.13,.07,.035):vec3(.62,.41,.26);if(hd<.24&&e.y<1.54&&e.y>1.36&&ax<.13)k=vec3(.15,.08,.04);if(length(e-vec2(-.2,1.02))<.075||length(e-vec2(.16,.92))<.07)k=vec3(.62,.41,.26);if(e.x>.1&&e.x<.32&&y>.72&&y<.9)k=vec3(.5,.07,.05);}
  else{bool gd=k.r-k.b>.25;vec2 o=abs(fract(mix(u,e,w)/1.15)-.5);float wo=smoothstep(.38,.1,px);float a=atan(o.y,o.x),l=length(o),ro=l-.23-.1*cos(a*4.);vec3 k2=gd?BL:GD,k3=gd?vec3(.45,.07,.05):vec3(.7,.67,.58);k=mix(k,l<.09?k3:k2,wo*smoothstep(px*.6+.001,-px*.6,ro)*step(.035,abs(ro+.05)));k=mix(k,k3,wo*smoothstep(.46-px*.5,.46+px*.5,max(o.x,o.y)));}
  float au=step(.3,k.r-k.b)*step(.3,k.g);vec4 nz=mt(13.,u*.31);c=k*mix(.62+.5*nz.r,.55+.75*r,w)*(.9+.3*ns.r);N=bp(N,(vec2(r,r2)-.5)*.34*w+(ns.rg-.5)*.1+(nz.rg-.5)*.3*(1.-w),1.);
  float s=smoothstep(.4,.48,max(f.x,f.y))*w;c*=1.-.55*s;f0=mix(vec3(.05),vec3(.95,.58,.18),au);kl=1.-.6*au;ks=(1.-.7*s)*mix(.9,.85,au);gz=mix(120.,60.,au);lm=au;}
 else if(m==42){ // асфальт моста: u вдоль, v поперёк от оси; сплошная, пунктир, край, накатанные колеи
  vec4 t=mt(3.,vP.xz*.33),t2=mt(16.,vP.xz*.07);t.a=mix(mt(3.,vP.zx*.071).a,t.a,smoothstep(.05,.008,px));float a=abs(u.y),fw=fwidth(u.y)*.7+.004,q=.75+.5*ns.g,d=smoothstep(.36,.33,abs(fract(u.x/9.)-.5)),l=smoothstep(.07+fw,.07-fw,abs(a-.17));
  l=max(l,max(smoothstep(.07+fw,.07-fw,abs(a-3.65)),smoothstep(.07+fw,.07-fw,abs(a-7.2)))*d);l=max(l,smoothstep(.07+fw,.07-fw,abs(a-10.6)));l*=min(1.,.09/fw);
  vec4 b=mt(13.,vP.xz*.23),b2=mt(13.,vP.xz*.05+.3);c=k*(.35+1.35*t.a)*(.6+.4*t.b)*(.88+.24*b.r)*(1.+.3*smoothstep(.5,.62,b2.r+(b.g-.5)*.25))*mix(.55,1.,t2.b)*(1.-.14*smoothstep(.55,.1,abs(fract(a/3.55)*2.-1.)));c=mix(c,vec3(.66,.66,.63),clamp(l*q,0.,1.));N=bp(N,t.rg,.8*smoothstep(.3,.02,fw));ks=.1;gz=20.;c=mix(c,vec3(.8,.84,.92),uWinter*.35*(1.-smoothstep(.1,.6,abs(fract(a/3.55)*2.-1.))*.8));}
 else if(m==43){ // металлические панели: u и v — номера панелей
  vec2 i=floor(u),f=abs(fract(u)-.5),fw=fwidth(u),j2=smoothstep(.485-fw,.5-fw*.4,f)*smoothstep(.45,.1,fw);float r=h2(i),v=smoothstep(.6,.15,max(fw.x,fw.y));c=k*(.95+.08*(r-.5)*v)*(.94+.08*ns.r)*(1.-.36*max(j2.x,j2.y));c=mix(c,c*vec3(.66,.63,.58),hid*.3);
  N=bp(N,(vec2(h2(i+3.),h2(i+9.))-.5)*.05*v,1.);f0=vec3(.2);ks=.9;gz=46.;kl=.85;c=mix(c,vec3(.86,.9,.98),snow);}
 else if(m==20){c=k*(.8+.3*ns.r);vec2 f=fract(u*3.)-.5;float a=atan(f.x,f.y),r=length(f),s=step(r,.17+.09*cos(a*5.));c=mix(c,vec3(.6,.32,.07),s);f0=mix(vec3(.06),vec3(1.,.65,.25),s);ks=.5+.5*s;gz=90.;lm=s;kl=1.-.6*s;}
 else if(m==18){vec2 q=u,id=floor(q+.5);float l=min(abs(fract(q.x)-.5),abs(fract(q.y)-.5)),g=smoothstep(.02,.05,l),F=.25+.75*pow(1.-max(dot(N,V),0.),4.);bool al=k.g<.001;
  vec3 q3=((al?vec3(.05):k)*.12+vec3(1.,.8,.5)*uNight*.3*(al?1.2+.5*n2(q*.9):(abs(vK.a-.75)<.02?.1+.95*step(h2(floor(q*.5+.5)+floor(vP.xz*.02)),.36):vK.a<.98?.42+.2*n2(q*vec2(.5,.9)):vP.x<-6900.&&vP.z<-4900.?.16+.6*step(h2(vec2(floor(vP.y/4.2),floor((vP.x+vP.z)/8.))),.42):(.22+.95*smoothstep(.3,.7,n2(vP.xz*.21+vP.y*.13)))*(.88+.24*h2(id)))))*(1.-F);
  float fw=max(length(dFdx(q)),length(dFdy(q))),e=mix(.9,g,smoothstep(.45,.12,fw));N=bp(N,(vec2(h2(id),h2(id+3.7))-.5)*.07*smoothstep(.45,.12,fw),1.);c=vec3(.3)*(.7+.5*ns.r);kl=1.-e;f0=vec3(.24);ks=e;gz=320.;ad=q3*e;ao=mix(ao,1.,.5);wg=false;}
 else if(m==26){c=k*(.86+.14*smoothstep(.04,.1,abs(fract(u.x*.62)-.5)));float sd=dot(normalize(vN),normalize(vec3(.55,-.35,.75)));ad=k*uNight*.95*(.22+.78*sd*sd)*(1.15-.55*u.y)*(.75+.25*n2(u*vec2(1.4,.6)));wg=false;}
 else if(m==19){kl=1.-uNight;ad=k*4.5*uNight;ks=.6;gz=120.;wg=false;}
 // огонь ростральных колонн: u −1..1, v 0..1
 else if(m==32){float y=u.y,n=fbm(vec2(u.x*1.7+vP.x*.3,y*2.2-uTime*1.9)),e=1.-abs(u.x+(n-.5)*.9*y)/(.95-.7*y)-y*y*.95+n*.55;if(e<.3)discard;kl=0.;ad=mix(vec3(3.4,.75,.06),vec3(9.,5.2,1.7),smoothstep(.35,.95,e));wg=false;}
 else if(m==1){c=vec3(.2,.192,.184)*(.7+.5*mt(5.,vP.xz/3.).a);}
 else if(m==4||m==9||m==14||m==29){c=k*(m==4?.42:1.)*(.8+.4*ns.r);if(m==14)ao*=.55;c=mix(c,vec3(.86,.9,.98),snow);}
