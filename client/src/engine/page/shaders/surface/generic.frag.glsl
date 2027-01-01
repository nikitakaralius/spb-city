// поверхности земли и предметов, мокрые и сухие
in vec3 vP,vN;in vec4 vK;in vec2 vT;flat in int vM;out vec4 O;uniform sampler2D uRas;uniform vec2 uRasS;
#ifndef LM
// шумы этого шейдера берём готовыми из слоя 13: вставленные в код n2 и fbm удваивали время его сборки
float n2t(vec2 p){return textureLod(uMt,vec3(p*.0625,13.),0.).b;}float fbt(vec2 p){return textureLod(uMt,vec3(p*.0625,13.),0.).r;}
#define n2 n2t
#define fbm fbt
#endif
#ifdef LM
#include "../materials/env-reflection.glsl"

#endif
#ifdef WETR
uniform sampler2D uRefl;uniform vec2 uRes;uniform float uRon,uSsr;uniform vec4 uLs[10];
// мокрая земля: лужи, круги от капель, отражение улицы
vec3 wet(vec3 col,vec3 V,float k,float d,float px,float pud){pud*=k;vec2 nn=vec2(n2(vP.xz*1.7+uTime*.6)-.5,n2(vP.xz*1.7-uTime*.6+7.)-.5)*.05;
 if(px<.03)for(int i=0;i<2;i++){vec2 q=vP.xz*(i==0?2.3:3.1)+float(i)*5.3,id=floor(q),f=fract(q)-.5;float r=h2(id),ph=fract(uTime*(.9+r*.5)+r*7.),l=length(f);float w=sin((l-ph*.45)*55.)*smoothstep(.09,.0,abs(l-ph*.45))*(1.-ph);nn+=f/max(l,.03)*w*.22;}
 vec3 N=normalize(vec3(nn.x*(1.-pud*.4),1.,nn.y*(1.-pud*.4)));float F=.03+.97*pow(1.-max(dot(N,V),0.),5.);vec3 r=reflect(-V,N);r.y=abs(r.y);vec3 rf=sky(r);
 if(uRon>.5){vec2 uv=gl_FragCoord.xy/uRes;uv.y=1.-uv.y;vec2 o=vec2(-N.x,-N.z)*vec2(.3,.5)*min(1.,14./d+.12);float j=h2(gl_FragCoord.xy)-.5,sp=mix(.075,.006,pud);vec3 a=vec3(0);for(int i=0;i<4;i++)a+=min(texture(uRefl,clamp(uv+o+vec2((h2(gl_FragCoord.yx+float(i))-.5)*sp*.16,(float(i)-1.5+j)/2.*sp),.002,.998)).rgb,vec3(5.));rf=a*.25;}
 // без зеркального прохода: дома темнее неба, под фонарями тёплые полосы от десяти ближних фонарей (uLs: x, z, высота, цвет)
 else{rf*=mix(.5,1.,smoothstep(.02,.45,r.y));if(uNight>.05){/* подсвеченные дома вокруг: тёплая полоса у горизонта, рваная по направлению */float an=atan(r.x,r.z)*7.,hb=mix(h1(floor(an)),h1(floor(an)+1.),smoothstep(.3,.7,fract(an)));rf+=vec3(1.,.66,.34)*uNight*(.05+.27*hb)*smoothstep(.12+.3*hb,.02,r.y);}}
 // полосы от фонарей нужны и там, где зеркало есть: в плёнке воды зеркальная картинка рвётся рябью и длинных полос не даёт
 if(uNight>.05){{vec3 r_=normalize(mix(reflect(-V,vec3(0,1,0)),r,.35));float l=length(r_.xz)+1e-4,e=r_.y/l;vec2 rd=r_.xz/l;vec3 a=vec3(0);for(int i=0;i<10;i++){vec2 q=uLs[i].xy-vP.xz;float L=length(q)+.5,c=(q.x*rd.y-q.y*rd.x)/L,d=(uLs[i].z-vP.y)/L-e;a+=mix(vec3(1.,.8,.55),vec3(1.,.56,.24),uLs[i].w)*exp(-c*c*mix(1100.,2400.,pud)-d*d*mix(9.,uRon>.5?12.:30.,pud))*step(0.,dot(q,rd))/(1.+L*.02);}col+=a*(.1+F)*uNight*(.35+.65*uNight)*k*uWet*mix(6.5,uRon>.5?5.5:11.,pud)*(.75+.5*n2(vP.xz*vec2(3.1,2.7)));}}
 float w_=clamp(F*mix(.62,1.,pud)+(uRon>.5?.05:.13)*pud,0.,1.)*k*uWet;if(uRon<.5)Rk=max(Rk,w_*mix(.4,1.,pud));return mix(col,rf,w_);}
#endif
// шов шириной w клетки, усреднённый по следу пикселя f: рисунок мощения виден до горизонта и не рябит
vec2 dX_,dY_;float jn(float x,float w,float f){x+=.5*w;f=max(f,.002);vec2 e=vec2(x+.5*f,x-.5*f),I=floor(e)*w+min(fract(e),vec2(w));return clamp((I.x-I.y)/f,0.,1.);}
float jn2(vec2 q,vec2 w,vec2 f){vec2 o=vec2(q.x+.5*mod(floor(q.y),2.),q.y);float a=mix(jn(o.x,w.x,f.x),w.x,smoothstep(.5,1.4,f.y)),b=jn(o.y,w.y,f.y);return 1.-(1.-a)*(1.-b);}
vec3 asphalt(vec2 p,float px){float a=fbm(p*.13),b=mix(h2(floor(p*70.)),.5,smoothstep(.004,.016,px));vec3 c=vec3(.088,.088,.091)*(.75+.55*a+(b-.5)*.5);float pt=smoothstep(.62,.64,n2(floor(p*.12)+.5+n2(p*.7)*.0));c*=1.-.16*pt;{vec2 w=mat2(.97,.24,-.24,.97)*p;vec2 g=floor(w/vec2(9.,6.));float h=h2(g+31.),q=fract(h*37.);vec2 z=abs(w-(g+vec2(.3+.4*q,.3+.4*fract(h*91.)))*vec2(9.,6.))-vec2(.5+2.2*fract(h*53.),.4+1.1*q);float d=max(z.x,z.y),e=max(px,.01);if(h<.34)c=mix(c*(1.-.45*smoothstep(.05+e,.03-e*.5,abs(d))*smoothstep(.08,.02,px)),c*(h<.2?.72:1.28),smoothstep(e,-e,d)*.8);
  if(px<.09){float l=abs(n2(p*.1+n2(p*.6)*.12+40.)-.5)*8.;c=mix(c,vec3(.022),smoothstep(.05+px,.02,l)*step(.5,n2(p*.07+7.))*.6*smoothstep(.09,.03,px));}}c=mix(c,vec3(.55,.58,.64)*(.55+.5*fbm(p*.7)),uWinter*smoothstep(.42,.62,fbm(p*.22+9.))*.55);vec2 q=floor(p/15.),o=(q+.15+.7*vec2(h2(q+3.),h2(q+9.)))*15.,z=abs(fract((p-o)*9.)-.5);float d=length(p-o),e=max(px,.008);vec3 l=d>.35?vec3(.02):vec3(.078,.074,.07)*(d>.29?.8:.5+.5*mix(step(.17,min(z.x,z.y)),.6,smoothstep(.01,.03,px)));return mix(c,l,smoothstep(.39+e,.39-e,d)*step(.35,h2(q+5.))*smoothstep(.12,.05,px));}
// Дворцовая: диабазовая брусчатка и гранитные полосы вокруг колонны
vec3 palace(vec2 w,float px){vec2 p=vec2(w.x*.809-w.y*.588,w.x*.588+w.y*.809),S_=vec2(5.2,7.6),q=p*S_,u=vec2(dX_.x*.809-dX_.y*.588,dX_.x*.588+dX_.y*.809),v=vec2(dY_.x*.809-dY_.y*.588,dY_.x*.588+dY_.y*.809),f=(abs(u)+abs(v))*S_;float j=jn2(q,vec2(.1,.14),f);q.x+=.5*mod(floor(q.y),2.);float r=h2(floor(q));vec3 c=mix(vec3(.105,.106,.115),vec3(.15,.143,.142),mix(r,.5,smoothstep(.4,1.3,max(f.x,f.y))))*(.75+.5*fbm(p*.21))*(1.-.55*j);
 float m=max(abs(p.x),abs(p.y)),aa=max(px*1.2,.03),b=0.;vec2 g=abs(fract(p/18.+.5)-.5)*18.;
#define LN(d,h) (smoothstep(h+aa,h-aa*.5,d)*min(1.,h*2./aa))
 if(m>17.)b=max(LN(g.x,.42),LN(g.y,.42));else b=max(LN(abs(m-16.6),.6),LN(abs(m-9.6),.45));
 vec2 e=abs(abs(fract(p/18.)-.5)*18.);float dg=abs(e.x+e.y-5.2)*.707,d2=abs(abs(p.x)-abs(p.y))*.707;if(m>18.)b=max(b,LN(dg,.26)*.8);else b=max(b,LN(d2,.3));
 vec2 k=fract(vec2(p.x+p.y,p.x-p.y)*.55);float jj=mix(1.,mix(.72,1.,smoothstep(.0,.05,min(k.x,k.y))),smoothstep(.06,.01,px));return mix(c,vec3(.33,.285,.265)*(.82+.3*fbm(p*.8))*jj,clamp(b,0.,1.)*.92);}
vec3 slab(vec2 p,float px){vec2 S_=vec2(1.9,2.9),q=p*S_,f=(abs(dX_)+abs(dY_))*S_;float j=jn2(q,vec2(.034,.05),f);q.x+=.5*mod(floor(q.y),2.);float r=mix(h2(floor(q)),.5,smoothstep(.4,1.3,max(f.x,f.y))),big=h2(floor(p*S_/vec2(6.,8.))+7.);return vec3(.2,.192,.184)*(.86+.2*r+.07*big)*(.8+.4*fbm(p*.3))*(1.-.62*j);}
// снег под ногами: натоптанные тропы, следы, на больших площадях полосы от трактора с валиками по краям; g — доля газона
vec3 snowY(vec2 p,float px,float g,vec3 c){float a=fbm(p*.5),t=n2(p*1.3);vec3 s=vec3(.7,.75,.84)*(.76+.28*a);vec2 w=p+vec2(n2(p*.06),n2(p*.06+9.))*14.;
 float u=abs(n2(w*.028+3.)-.5),v=abs(n2(w*.035+17.)-.5),e=min(px*.03,.05),h=(smoothstep(.05+e,.022-e*.4,u)+smoothstep(.055+e,.026-e*.4,v)*.8)*(1.-.8*g);h=min(h,1.);
 float sq=max(max(smoothstep(165.,140.,length(p)),smoothstep(135.,115.,length(p-vec2(-470.,560.)))),smoothstep(110.,90.,length(p-vec2(480.,470.))))*(1.-smoothstep(.0,.1,g));
 if(sq>0.){vec2 q=vec2(p.x*.809-p.y*.588,p.x*.588+p.y*.809);q.x+=(n2(p*.35)-.5)*.5;vec2 z=vec2(q.x/8.,q.y/8.),f=fract(z);float k=max(step(h2(vec2(floor(z.x),3.)),.42)*smoothstep(0.,.03+px*.1,min(f.x,1.-f.x)),step(h2(vec2(floor(z.y),8.)),.14)*smoothstep(0.,.03+px*.1,min(f.y,1.-f.y)));
  float b=min(min(f.x,1.-f.x),min(f.y,1.-f.y))*8.;s=mix(s,vec3(.86,.9,.97),smoothstep(.9,.2,b)*sq*(1.-k)*.8);
  float st=.32+.3*smoothstep(.45,.75,n2(q*vec2(.12,1.9)))+.25*smoothstep(.55,.7,a);h=mix(h,0.,k*sq);s=mix(s,mix(c,vec3(.6,.64,.71),st),k*sq);}
 s=mix(s,mix(c*.8+.12,vec3(.5,.5,.52)*(.8+.4*t),.55+.3*a),h*.8);
 if(px<.06){vec2 q=p*vec2(2.6,2.2)+vec2(t,a);vec2 f=(fract(q)-.5)*vec2(1.6,1.),i=floor(q);float r=h2(i);if(r>.8-.3*h)s*=1.-.26*smoothstep(.2,.1,length(f+vec2(r-.8,.1)))*smoothstep(.06,.02,px);}
 return s;}
vec3 grass(vec2 p,float px){float a=fbm(p*.21),b=mix(n2(p*13.)*n2(p*31.)*2.,.46,smoothstep(.012,.075,px))+(n2(p*1.7)-.5)*.35*smoothstep(.7,.2,px);float d=smoothstep(.55,.8,fbm(p*.083+3.));vec3 c=mix(vec3(.05,.076,.021),vec3(.092,.112,.036),a);c=mix(c,vec3(.125,.115,.05),d*.45)*(.55+.9*b);c=mix(c,c*vec3(1.45,1.2,.9),smoothstep(.5,.8,n2(p*.017+2.))*.6);if(px<.03){float w=h2(floor(p*3.1));vec2 f=fract(p*3.1)-.5-(vec2(h2(floor(p*3.1)+7.),w)-.5)*.6;if(w>.93)c=mix(c,vec3(.75,.6,.05),smoothstep(.11,.07,length(f))*smoothstep(.03,.01,px));}return mix(c,vec3(.72,.77,.86)*(.85+.2*a),uWinter);}
#ifdef WETR
#include "../puddle-layers.glsl"

#endif
#ifdef DECAL
#include "../road-decal.glsl"

#endif
#include "../../water/shaders/caustics.glsl"

void main(){
#include "../common/clip-discard.glsl"

 vec3 N=normalize(vN),V=normalize(uCam-vP);dX_=dFdx(vP.xz);dY_=dFdy(vP.xz);float pa=length(dFdx(vP)),pb=length(dFdy(vP)),px=max(pa,pb);if(abs(N.y)>.7)px=min(px,1.6*sqrt(pa*pb));vec3 k=lin(vK.rgb),c=k;float ao=1.,wk=1.;int m=vM;
 // итог: c·свет·kl + металл(mc)·km + небо в отражении·ke + ad; wg — может ли намокнуть
 vec3 ad=vec3(0),mc=vec3(0),rv=reflect(-V,N);float kl=1.,km=0.,ro=.1,ke=0.,A=1.,ro_=0.;bool wg=true;
 // решётки оград: в альфе рисунок*64 + высота*20 — 0 парковая с пиками, 1 сварная, 2 трезубцы
 if(m==10&&vK.a<.99){if(dot(N,V)<0.)discard;/* лицо и изнанка лежат в одной плоскости: рисуем только сторону к зрителю, иначе мелькают */float q=floor(vK.a*255.+.5),t=floor(q/64.),H=(q-t*64.)*.05,u=vT.x,h=vT.y,w=.01+px*.35,e=w+.012+px*.3,s=t<.5?.15:t<1.5?.1:.34,x=abs(fract(u/s)-.5)*s,a=0.,b=w;
  if(t<.5)b=h>H-.2?mix(w*.2,w+.016,clamp((H-h)*9.,0.,1.))*step(h,H-.02):w;
  if(t>2.5){/* завитки Михайловского сада */float s=1.12,g=floor(h/s),X=(fract(u/s)-.5)*s,Y=h-(g+.5)*s,r=length(vec2(X,Y)),f=atan(Y,X)*mix(1.,-1.,mod(floor(u/s)+g,2.)),d=abs(fract(r/.2-f*.15915)-.5)*.2;w=.02+px*.35;e=w+.02;a=smoothstep(e,w,min(r<.5?d:abs(r-.52),min(abs(r-.52),abs(h-.03))));a=max(a,smoothstep(.1,.08,r));}else{a=smoothstep(b+.012+px*.3,b,x);if(t>1.5){float y=(h-H*.4)/(H*.4);if(y>0.&&y<1.)a=max(a,smoothstep(e,w,abs(x-.1*sqrt(y))));a=max(a,smoothstep(e,w,abs(h-.05)));a=max(a,smoothstep(e,w,abs(h-H*.4)));}
  else{a=max(a,smoothstep(e+.008,w+.008,abs(h-.14)));a=max(a,smoothstep(e+.008,w+.008,abs(h-H+(t<.5?.32:.03))));}if(t<.5&&H>2.1){/* пояс колец под пиками */a=max(a,smoothstep(e+.006,w+.006,abs(length(vec2(fract(u/.4)-.5,(h-H+.54)/.4))-.42)*.4));a=max(a,smoothstep(e+.008,w+.008,abs(h-H+.76)));}}
  a*=mix(1.,.5,smoothstep(.02,.1,px));if(a<.5&&(px<.05||h2(gl_FragCoord.xy)>a))discard;}
 else if(m==10){float zz=floor(vT.y*.5+.1),u=vT.x,h=vT.y-zz*2.,H=1.05;/* рисунок: 0 кольца, 1 Мойка — сплетённые овалы, 2 прямые прутья */float post=abs(fract(u/2.4)-.5)*2.4,a=0.;float w=.012+px*.35;a=max(a,step(1.2-.05-w,post));a=max(a,smoothstep(w+.03,w,abs(h-.95)));a=max(a,smoothstep(w+.02,w,abs(h-.12)));a=max(a,smoothstep(w+.02,w,abs(h-.78)));vec2 q=vec2(fract(u/.36)-.5,(h-.45)/.36);float b=abs(length(q)-.42)*.36;if(zz==1.){float y=.3*cos(u*10.472),d=1./sqrt(1.+9.87*(1.-y*y*11.11));b=min(abs(h-.45-y),abs(h-.45+y))*d;q=vec2(fract(u/.15)-.5,(h-.865)/.15);b=min(b-.006,abs(length(q)-.4)*.15);a=max(a,smoothstep(w+.016,w,b));}else a=max(a,vK.r>.3||zz==2.?smoothstep(w+.012,w,abs(fract(u/.15)-.5)*.15):max(smoothstep(w+.012,w,b),smoothstep(w+.012,w,abs(q.x)*.36)));a*=mix(1.,.55,smoothstep(.03,.12,px));if(a<.5&&(px<.06||h2(gl_FragCoord.xy)>a))discard;}
if(m==31){if(px>.06)discard;float q=vT.x/.12,i=floor(q),r=h1(i+floor(vP.x+vP.z)*0.),l=vT.y/(.15+.75*r*n2(vec2(vT.x*.55,3.)));if(l>1.||abs(fract(q)-.5)>.46*(1.-l*l)||r<.25)discard;}
#ifdef DEPTH
 O=vec4(1);
#else
#ifdef DECAL
 if(m==25){O=vec4(vec3(.012,.013,.016)+uAmbT*.02,min(1.,vT.x*1.5)*clamp((1.-abs(vT.y))/max(fwidth(vT.y),1e-4),0.,1.));return;}
#endif
// каждый вариант собирает только свои материалы: DECAL — разметка и провода, WETR — земля, LM — памятники, без метки — город
#ifdef DECAL
 if(m==35){ // люк с паром
  if(N.y>.5){float d=length(vT)*.55;if(d>.5)discard;vec2 z=abs(fract(vP.xz*9.)-.5);c=mix(vec3(.02),vec3(.12,.108,.1),smoothstep(.16,.24,min(z.x,z.y)))*smoothstep(.0,.02,abs(d-.33));A=smoothstep(.4+px,.39,d);A=max(A,.5*smoothstep(.5,.4,d));wg=false;}
  else{float y=vT.y,t=uTime*.55+vK.r*40.;float n=fbm(vec2(vP.x+vP.z+(y*y)*.8*sin(t*.3),y*2.1-t)*1.5),w=(.3+.6*y);float xx=(vT.x+.3*sin(y*3.+t*.7)*y+(n-.5)*.5*y)/w;float a=exp(-xx*xx*2.2)*smoothstep(1.,.8,abs(vT.x))*(.15+.85*smoothstep(.25,.7,n))*smoothstep(0.,.12,y)*smoothstep(1.,.35,y)*abs(dot(N,V))*(.06+.08*uNight+.4*uWinter+.2*uWet)*smoothstep(.8,3.,length(uCam-vP));if(a<.004)discard;O=vec4(uAmbT*.9+uSunC*.12+lamps(vP,vec3(0,1,0))*.55,a);return;}}
 else if(m==5){float hw=abs(vK.r*255./10.*3.4)*.5;float ln=floor(vK.r*25.5+.5),W=0.;float s=vT.x,o=vT.y;bool ow=vK.g>.5;float w=.075+px*.3;float full=hw;float x=o;
  float rw=max(ln,1.);int bt=int(vK.g*255.+.5);float lw=((bt&16)!=0?vK.b*255./(8.*rw):3.4),lq;vec4 rq=road5(s,o,vK.b*255./16.,rw,lw,px,(o>0.?(bt&64):(bt&32))!=0,lq);rq*=vK.a;float pos=x/lw+rw*.5;float e=abs(pos-floor(pos+.5))*lw;float id=floor(pos+.5);
  if(id>.5&&id<rw-.5){bool mid=!ow&&abs(id-((bt&16)!=0?float(bt&15):rw*.5))<.3;int mode=int(vK.r*255.+.5)%10;bool customLine=mode==2||(mode==1&&mid);float dsh=customLine?0.:step(fract(s/(mid?9.:12.)),mid?.66:.33);W=smoothstep(w+px*.4,w-px*.4,e)*dsh;}
  W*=.55+.45*n2(vP.xz*3.);W*=smoothstep(.35,.12,px);W*=.75+.3*n2(vP.xz*.7);W*=1.-uWinter*.7*fbm(vP.xz*.4);if(W<.03&&lq<.01){if(rq.a<.02)discard;O=vec4(vec3(0),rq.a*(1.-.6*uWet));return;}ov(rq,vec3(.5,.5,.48),W);if(rq.a<.02)discard;c=rq.rgb/rq.a;A=rq.a;wg=false;}
 else if(m==60){c=vec3(.86,.86,.82);A=.96*(1.-smoothstep(125.,275.,length(uCam-vP)))*(1.-uWinter*.35);wg=false;}
 else if(m==61){float f=abs(fract(vT.y)-.5);
  c=vT.x>.5 && mod(floor(vT.y),2.)>.5 ? vec3(.79,.55,.09) : vec3(.85,.85,.82);
  float band=1.-smoothstep(.20,.29,f);A=band*.96*(1.-smoothstep(125.,275.,length(uCam-vP)))*(1.-uWinter*.35);wg=false;}
 else if(m==6){float z=fract(vT.y/1.);float W=smoothstep(.02+px,.0,abs(z-.5)-.25);bool ye=mod(floor(vT.y),2.)>.5;W*=.5+.5*n2(vP.xz*2.5);W*=smoothstep(.5,.2,px)*.8+.2;W*=1.-uWinter*.6*fbm(vP.xz*.5);if(W<.03)discard;c=ye?vec3(.65,.5,.12):vec3(.66);A=W;wg=false;}
 else if(m==7||m==13){float o=abs(vT.y),e=abs(o-.76);float r=smoothstep(.04+px*.5,.03,e);vec3 g=m==7?vec3(.12,.115,.11):vec3(.16,.14,.12);if(m==7){vec2 q=vec2(vT.x/1.2,vT.y/.8);vec2 f=fract(q);g*=(.75+.3*h2(floor(q)))*(min(min(f.x,1.-f.x)*1.2,min(f.y,1.-f.y)*.8)<.02+px*.3?.6:1.);}else{g*=.6+.8*h2(floor(vP.xz*9.));if(fract(vT.x/.6)<.4&&o<1.3)g=vec3(.2,.19,.18);}
  A=m==7?(o<1.25?.85:0.):1.;c=m==7?g*(.55+.45*smoothstep(.045,.115,e)):g;kl=1.-r;km=r;mc=m==7?vec3(.21,.22,.23):vec3(.55);A=max(A*smoothstep(.6,.2,px),r);wg=false;}
#elif defined(LM)
#include "../materials/lightmapped-material.glsl"

#else
 vec3 As=vec3(0),Sl=vec3(0);
#if !defined(WETR)&&!defined(LM)
 vec3 Gr=m==8||m==12?grass(vP.xz,px):vec3(0);
#endif
#ifdef WETR
 float gl=0.,gA=0.,gS=0.,low=0.,gr_=0.;vec2 nA=vec2(0),nS=nA;
 // asphW и slabW вызываются в одном месте: каждая вставка — лишние секунды сборки
 vec3 t=vec3(0);float sl=0.,g=0.,a=0.,s=0.,tt=0.,r=0.,asz=0.,sq=0.;bool qs=m==0&&vK.r>.4,qa=m==0&&!qs;
 if(m==1||m==12){vec2 ru=vec2(vT.x/500.,1.-vT.y/500.);t=texture(uRas,ru).rgb;if(px<.12){vec2 R=vec2(textureSize(uRas,0)),e=1.3/R;vec3 a=textureLod(uRas,ru+e,0.).rgb,b=textureLod(uRas,ru-e,0.).rgb,d=textureLod(uRas,ru+vec2(e.x,-e.y),0.).rgb,h=textureLod(uRas,ru+vec2(-e.x,e.y),0.).rgb;float sm=smoothstep(.12,.08,px);sl=length(vec2(a.g+d.g-b.g-h.g,a.g+h.g-b.g-d.g))/(4.*e.x*500.);
   // кубический сплайн вместо билинейного: край асфальта без ступенек
   vec2 q=ru*R-.5,f=fract(q);q-=f;vec2 f2=f*f,f3=f2*f,w0=(1.-3.*f+3.*f2-f3)/6.,w1=(4.-6.*f2+3.*f3)/6.,w3=f3/6.,w2=1.-w0-w1-w3,g0=w0+w1,g1=w2+w3,h0=(q-.5+w1/g0)/R,h1_=(q+1.5+w3/g1)/R;
   vec3 bs=(textureLod(uRas,h0,0.).rgb*g0.x+textureLod(uRas,vec2(h1_.x,h0.y),0.).rgb*g1.x)*g0.y+(textureLod(uRas,vec2(h0.x,h1_.y),0.).rgb*g0.x+textureLod(uRas,h1_,0.).rgb*g1.x)*g1.y;t=mix(t,bs,sm);}float n=(n2(vP.xz*3.3)-.5)*.17;vec3 w=smoothstep(.32,.68,t+n*vec3(1,0,1)*step(.02,t)*step(t,vec3(.98)));w.g=smoothstep(.44,.56,t.g);w.r=min(w.r,1.-w.g);g=w.r;a=w.g;s=w.b;tt=g+a+s;wk=1.-smoothstep(.15,.6,g)-.4*s;
   // считаем только то, что видно в этой точке: плиты, асфальт, газон
   r=length(vP.xz);sq=smoothstep(.1,.17,t.r)*step(t.g,.3);/* площади и плитка из карты: ровное мощение без асфальтовых пятен (метка в raster, worker.js) */asz=r>900.?(1.-sq)*smoothstep(.45,.6,ng(vP.xz+60.,.017).r)*smoothstep(1000.,1250.,length(vP.xz-vec2(300.,150.))):0.;qa=a>.01||asz>.01;qs=tt<.55&&asz<.99&&r>160.;}
 if(qa)As=asphW(vP.xz,px,nA,gA);if(qs)Sl=slabW(vP.xz,px,nS,low,gS);
 if(m==0){if(qa&&uWinter>.01){float k=uWinter*.8*smoothstep(.34,.56,ng(vP.xz+20.,.35).r);As=mix(As,vec3(.55,.58,.66)*(.8+.4*ng(vP.xz,1.7).b),k);nA*=1.-k*.6;}N.xz+=qs?nS:nA;gl=qs?gS:gA;}
#else
 if(m==0||m==1||m==12){Sl=slab(vP.xz,px);As=asphalt(vP.xz,px);/* мосты: та же фактура, что у земли рядом */vec4 t=mtg(3.,vP.xz*.5,dX_*.5,dY_*.5);As=(As*.45+vec3(.073,.072,.072))*(.42+1.35*t.w)*(.5+.5*t.z);if(m==0){/* тон как у asphW в ground.js */float g=mtg(13.,vP.xz*.0081,dX_*.0081,dY_*.0081).z;As*=mix(.75,1.15,g)*(uMq>1.5?.66:.95);if(uWinter>.01){vec4 w=mtg(13.,(vP.xz+20.)*.0219,dX_*.0219,dY_*.0219);As=mix(As,vec3(.55,.58,.66)*(.8+.4*g),uWinter*.8*smoothstep(.34,.56,w.x*.498+.502));}if(vK.g<.2)As*=.35;N.xz+=t.xy*.5;}}
#endif
 if(m==0)c=vK.r>.4?Sl:As;
#if defined(PHL)&&!defined(WETR)&&!defined(LM)
 if(m==0&&vK.r<=.4){/* асфальт моста — той же формулой, что короткая земля телефона (pho_far.js) */c=vec3(.112,.112,.111)*(.7+.6*nz(vP.xz*.09).r);if(px<.12)c*=mix(1.,.62+.76*nz(vP.xz*2.3).b,smoothstep(.12,.04,px));N=normalize(vN);}
#endif
#ifdef WETR
 else if(m==1||m==12){if(sq>.01){low-=.3*sq;if(t.b>.1){/* полосы и цвет: Московская — светлая плита, Ленина — красная с серым */vec2 p=vP.z<0.?mat2(.966,-.259,.259,.966)*vP.xz:vP.xz;vec2 b=abs(fract(p/vec2(9.6,14.4))-.5);float f=smoothstep(.1,.17,t.b)*sq,l=smoothstep(.46-px*.05,.465,max(b.x,b.y));Sl*=mix(vec3(1.),vP.z<0.?mix(vec3(1.35,.78,.66),vec3(1.12),l):mix(vec3(1.3,1.24,1.18),vec3(.92,.86,.82),l),f);}}vec3 pv=mix(Sl,As*1.12,asz);nS=mix(nS,nA,asz);gS*=1.-asz;{if(r<175.){float k=smoothstep(175.,160.,r);vec2 w_=palP(vP.xz,V,px);vec3 q=palace(w_,px);nS*=1.-k;gS*=1.-k;palW(w_,px,V,q,nS,gS,k);pv=mix(pv,q,k);}}
  {float a_=clamp(a,0.,1.);gr_=clamp(g+s,0.,1.);nS=mix(nS,nA,a_)*(1.-gr_);gl=mix(gS,gA,a_)*(1.-gr_);}

  c=pv;if(tt>.01)c=mix(pv,((s>.01?sandW(vP.xz,px,nS,s):vec3(0))*s+As*a+(g>.01?lawnW(vP.xz,px,nS):vec3(0))*g)/tt,smoothstep(.0,.55,tt));if(s>.5&&t.g>.1)c=mix(c*(.82+.36*ng(vP.xz,.013).b),vec3(.085,.1,.036)*(.6+.8*ng(vP.xz,.9).r),.85*s*smoothstep(.1,.17,t.g)*smoothstep(.5,.62,ng(vP.xz+70.,.017).r+.35*(ng(vP.xz,.31).b-.5)));if(uWinter<.5){float e=g*(1.-g)*4.,d=ng(vP.xz+30.,.21).b;c=leaves(c,vP.xz,px,uAut>.01?uAut*smoothstep(.25,.75,d)*(.25+.6*max(e,g)):e*.35*smoothstep(.35,.7,d)+.012);}else{float ks=ng(vP.xz+20.,.35).r,k=mix(.7+.3*smoothstep(.3,.55,ks),.82*smoothstep(.36,.56,ks),clamp(a,0.,1.));vec2 n_=vec2(0);float l_=0.;c=mix(c,snowW(vP.xz,px,tt>.01?g/tt:0.,c,n_,l_,V),uWinter*k);nS=mix(nS,n_,k);gl=mix(gl,l_,k);}N.xz+=nS;
  if(sl>.12&&t.g>.05&&t.g<.95){float ds=abs(t.g-.47)/sl;float cu=smoothstep(.08+px,.08-px*.5,ds)*smoothstep(.12,.05,px)*smoothstep(.12,.25,sl);c=mix(c,vec3(.25,.243,.232)*(.8+.35*n2(vP.xz*6.)),cu*(1.-.6*uWinter));}}
#else
 else if(m==1){c=mix(Sl,vec3(.115,.113,.112)*(.8+.4*fbm(vP.xz*.4)),smoothstep(.45,.6,fbm(vP.xz*.017+4.))*smoothstep(1000.,1250.,length(vP.xz-vec2(300.,150.))));if(uWinter>0.)c=mix(c,vec3(.68,.73,.82)*(.75+.3*fbm(vP.xz*.5)),uWinter*(.45+.55*smoothstep(.3,.6,fbm(vP.xz*.35+2.))));}
#endif
 else if(m==2){vec2 q=vec2(vT.x/1.3,vT.y/.52);if(abs(N.y)>.7)q=vP.xz*vec2(.8,1.2);q.x+=.5*mod(floor(q.y),2.);vec2 f=fract(q);float j=min(min(f.x,1.-f.x)*1.3,min(f.y,1.-f.y)*.52);c=k*.62*(.72+.35*h2(floor(q)));vec4 g=mtP(2.,vP,N,1.5,.9);c*=(.45+1.1*g.w)*(.55+.45*g.z);c*=mix(1.,smoothstep(.0,.02+px,j)*.45+.55,smoothstep(.15,.03,px));c=mix(c,vec3(.05,.06,.035),smoothstep(-.9,-2.3,vP.y)*.75);ro_=mix(.6,.3,uWet);if(uWinter>0.&&N.y>.6)c=mix(c,vec3(.8,.84,.92),uWinter*.8);}
 else if(m==9||m==14||m==15||m==29){vec4 t=mtP(0.,vP,N,2.3,.7);c=k*(.66+.66*t.w)*(.6+.4*t.z);if(uWinter>0.)c=mix(c,vec3(.86,.9,.98),uWinter*smoothstep(.55,.8,N.y));if(m==14)ao=.55;else ro_=.5;}
#ifndef WETR
 else if(m==32){float q=n3(vP*19.)*smoothstep(.12,.03,px);c=k*(.62+.5*n3(vP*5.)+.9*q*q-.25*smoothstep(.12,.03,px));if(uWinter>0.)c=mix(c,mix(vec3(.12,.085,.055)*(.5+q),vec3(.8,.85,.93),smoothstep(.5,.8,N.y+.5*n3(vP*3.)*step(.3,N.y))),uWinter);}
 else if(m==31){c=vec3(.62,.72,.8);ke=.35;wg=false;}
 else if(m==30){vec4 t=mtP(11.,vP,N,2.,1.1);float n=nz(vP.xz*3.1).r,h=n+(vP.y-.3)*.6;c=k*.95*mix(vec3(.42,.4,.38),vec3(.97,.98,1.02),smoothstep(.2,.48,h))*(.62+.38*t.z)*(.8+.4*t.w);c+=step(.96,t.w)*.5*smoothstep(.03,.008,px);}
 else if(m==34){c=k*.8;ad=k*uNight*1.9;wg=false;} // светится ночью: лампочки, витрина ларька, циферблат
 else if(m==33){ // афиша: цвет из номера, крупное пятно, строки
  vec3 q=vK.rgb;float g=floor(vT.x);vec2 u=vec2(fract(vT.x),vT.y>1.01?vT.y/2.35:vT.y);q=fract(q+vec3(.37,.61,.17)*g);vec3 a=lin(vec3(.25+.7*q.x,.25+.6*q.y,.25+.65*q.z)),b=lin(vec3(.9-.6*q.y,.85-.7*q.z,.8-.6*q.x));c=mix(a,b,smoothstep(.01,-.01,length(vec2(u.x-.3-.4*q.y,(u.y-.62)*1.6))-.18-.2*q.x));if(u.y<.34)c=mix(a*.6,vec3(.75),step(abs(fract(u.y*11.)-.5),.2)*step(.1,u.x)*step(u.x,.35+.55*fract(q.z*9.+floor(u.y*11.)*.37)));if(min(u.x,1.-u.x)<.03||min(u.y,1.-u.y)<.02)c=vec3(.5);ad=c*uNight*1.1;wg=false;}
 else if(m==3){ // кровельное железо: фальцы, листы, ржавчина — слой 7 (mat.js); vK.a<.97 — новая ровная кровля
  vec2 u=vec2(vT.x/2.48,vT.y/2.4),z=vP.xz,id=floor(vec2(vT.x/.62,vT.y/1.9));vec4 t=mt(7.,u+vec2(0.,floor(vT.x/2.48)*.37)),b=nz(z*.21),b2=nz(z*.037+3.),st=uMq>.5?mt(9.,vec2(vT.x*.31,vT.y*.17)):vec4(.5,.5,.5,.3);float nw=step(vK.a,.97),h_=h2(id),r_=b2.b*.55+b.r*.35+st.w*.3+(t.w-.45)*.7-nw*.35,rs=smoothstep(.49,.68,r_);
  // фальц: тень у стоячего шва и лист чуть другого тона видны и сверху
  float sd=(.5-abs(fract(vT.x/.62)-.5))*.62,l=smoothstep(.035+px*.75,.012,sd)*min(1.,.05/px+.12);c=k*mix(.6+.4*h_,.86,nw*.6)*(.55+.75*b.r)*(.72+.6*min(t.w,.6))*(.45+.55*t.z)*(1.-.4*st.w*(1.-nw));
  c=mix(c,mix(vec3(.2,.075,.03),vec3(.1,.05,.032),b.g)*(.6+.8*h_),rs*.85);c*=1.-.5*l;
  {vec3 h=vec3(N.x,0.,N.z);if(dot(h,h)>.002){vec3 T=normalize(vec3(-N.z,0.,N.x));N=mtN(t,N,T,cross(T,N),.9);}}ro_=mix(.55,.85,rs);ao=.5+.5*t.z;
  if(uWinter>0.){c=mix(c,vec3(.86,.9,.98)*(.9+.15*b.r),uWinter*smoothstep(.25,.5,vN.y+(b.r-.5)*.3));ro_=mix(ro_,0.,uWinter);}}
 else if(m==4){vec4 t=mt(3.,vP.xz*.4),b=nz(vP.xz*.23),b2=nz(vP.xz*.05+5.);c=k*.42*(.5+.75*b.r)*(.55+1.3*t.w)*(.6+.4*t.z);c=mix(c,c*vec3(1.9,1.8,1.65)+.012,smoothstep(.52,.6,b2.r+(b.g-.5)*.25)*.6);c*=1.-.45*smoothstep(.56,.62,b2.g+(b.r-.5)*.3);N=normalize(N+vec3(t.x,0.,t.y)*.7);if(uWinter>0.)c=mix(c,vec3(.86,.9,.98)*(.8+.3*b.r),uWinter*.95);}
 else if(m==11){kl=0.;km=1.;ro=.06;mc=vec3(1.,.66,.22)*(.85+.25*n3(vP*3.));if(uWinter>0.&&N.y>.75){km=1.-uWinter*.3;ad=vec3(.8)*uAmbT*uWinter*.3;}wg=false;}
#ifndef LM
 // земля дальней клетки вместе с крышами: то же смешение, что у WETR, без бортов и луж
 else if(m==12){vec3 t=texture(uRas,vec2(vT.x/500.,1.-vT.y/500.)).rgb;float n=(n2(vP.xz*3.3)-.5)*.17;vec3 w=smoothstep(.32,.68,t+n*vec3(1,0,1)*step(.02,t)*step(t,vec3(.98)));w.g=smoothstep(.44,.56,t.g);w.r=min(w.r,1.-w.g);float g=w.r,a=w.g,s=w.b,tt=g+a+s;
  c=mix(Sl,vec3(.115,.113,.112)*(.8+.4*fbm(vP.xz*.4)),smoothstep(.45,.6,fbm(vP.xz*.017+4.))*smoothstep(1000.,1250.,length(vP.xz-vec2(300.,150.))));if(tt>.01)c=mix(c,(vec3(.24,.19,.13)*(.75+.4*fbm(vP.xz*.8))*s+As*a+Gr*g)/tt,smoothstep(0.,.55,tt));if(uWinter>0.)c=mix(c,snowY(vP.xz,px,tt>.01?g/tt:0.,c),uWinter*(1.-a)*(.7+.3*smoothstep(.3,.55,fbm(vP.xz*.35+2.))));}
 else if(m==8){float q=n2(vP.xz*1.7),w=vP.y+n2(vP.xz*.6)*.9+q*.35;c=mix(Gr,vec3(.085,.066,.043)*(.6+.8*n2(vP.xz*6.)),smoothstep(-.75,-1.25,w));c=mix(c,vec3(.03,.032,.02),smoothstep(-1.55,-1.95,vP.y+q*.2));c=mix(c,vec3(.13,.125,.115)*(.7+.6*q),step(.8,n2(vP.xz*2.6+vP.y*1.9+40.))*smoothstep(-1.1,-1.5,vP.y)*smoothstep(.12,.04,px));if(uWinter>0.)c=mix(c,vec3(.7,.75,.84),uWinter*smoothstep(-1.9,-1.4,vP.y)*(.6+.4*q));}
 else if(m==24){vec4 q=texture(uRas,vT*2./uRasS);if(vK.a<.5&&q.a<.35)discard;vec3 s=lin(q.rgb/max(q.a,.2));c=s*.8;ad=s*uNight*2.4;wg=false;}
#endif
#endif
#endif
#ifdef LM
#include "../materials/lightmapped-lighting.glsl"

#else
#ifdef WETR
 if(uWet>.01&&wg){wk=max(wk,0.)*(1.-.85*uWinter);if(m==2)wk*=.7;c*=1.-uWet*(.2+.28*wk);}
#else
 if(uWet>.01&&wg){c*=1.-uWet*.22;if(m==3||m==2)ke=uWet*.35*pow(1.-max(dot(N,V),0.),3.);}
#endif

 if(vN.y<-.7&&distance(vK.rgb*255.,vec3(151,141,137))<.4?vP.y<9.:vP.y<-.12&&N.y<.4)ad+=c*cauL(vP,normalize(vN),distance(uCam,vP));
#ifdef WETR
 float pu=0.;if(N.y>.5&&m!=2&&wg&&uPud>.01&&px<1.2){vec2 h_=pudF(vP.xz,low)*(1.-gr_)*(1.-uWinter);pu=h_.x;float h=h_.y;c*=1.-.45*max(h,pu)*(1.-uWet);N=normalize(mix(N,vec3(0,1,0),pu));}else N=normalize(N);
 vec3 gN=normalize(vN),gN2=gN;
#else
 vec3 gN=N;
#endif
 float S=dot(N,uSun)>0.?shadow(vP,gN):0.;vec3 L0=lamps(vP,N),q=litS(c,N,ao,S,L0)*kl+ad,r0=reflect(-V,N),r1=r0;/* небо в отражении — одна вставка: направление по тому, что здесь блестит */if(ro_>0.){ro_*=1.-.35*uWet;r1=normalize(r0+N*ro_*ro_);}if(ke>0.)r1=rv;if(km>0.)r1=normalize(r0+N*ro);
#ifdef WETR
 if(pu>.01){vec2 r_=(vec2(n2(vP.xz*2.1+uTime*.35),n2(vP.xz*2.1-uTime*.35+7.))-.5)*.012;gN2=normalize(vec3(r_.x,1.,r_.y));r1=reflect(-V,gN2);r1.y=abs(r1.y);}
#endif
 vec3 e1=env(r1);if(ro_>0.){float R_=glR(N,V,ro_,.045,ao);q+=uSunC*(glS(N,V,ro_,.045)*S)+e1*R_;if(uWet<.01||N.y<.9)A=1.-min(Rk,.95);}
 if(m==9){float h=length(N.xz);if(h>.3)q+=c*uSunC*vec3(.118,.094,.065)*max(.3-.7*dot(N.xz/h,uSun.xz),0.);} // колонны, эркеры и аттики: тот же отсвет, что у стены
 if(ke>0.)q+=e1*ke;if(km>0.)q+=metalE(mc,N,r0,e1,S,L0)*km;
#ifdef WETR
 // блик низкого солнца на граните и накатанном асфальте
 if(m!=2&&gl>0.&&wg){float F=pow(1.-max(dot(N,V),0.),3.);float ro=mix(.8,.32,min(gl,1.));q+=min(spec(N,V,ro,.04)*1.3,uSunC*.08)*smoothstep(0.,.6,gl)*S+e1*F*gl*.05;}
 if(uWet>.01&&wg&&gN.y>.9&&wk>.01)q=wet(q,V,wk,length(uCam-vP),px,pu);
 else if(pu>.01){vec3 n=gN2;/* ночью освещённая стена ярче земли в десять раз: без ослабления лужа читается наклейкой */float F=(.04+.96*pow(1.-max(dot(n,V),0.),5.))*pu*pu*smoothstep(1.2,.5,px)*(1.-.45*uNight);vec3 R=r1,e_=e1;if(uSsr<.5){/* без отражения по кадру: внизу тёмные дома, выше небо, переход широкий, иначе в луже виден прямоугольник */e_=mix(uAmbB*.35+uSunC*.02+uNight*vec3(.03,.018,.008),e_*.85,smoothstep(.1,.6,R.y+(n2(vP.xz*1.3)-.5)*.16));}else e_*=1.-.55*uNight;/* ночью небо у горизонта светлое, а напротив лужи стоят дома */F*=.55+.45*S;/* в тени светлая стена напротив иначе кажется пролитой краской */q=mix(q*(1.-.35*pu*(1.-smoothstep(.0,.5,F))),e_,F);/* темним землю до зеркала: post.js вычтет ровно это небо, иначе лужа у тёмной стены рыжая */q+=uSunC*S*pow(max(dot(R,uSun),0.),900.)*1.5*pu;A=1.-min(F,.95);}
#endif
#endif
#ifndef DECAL
 if(m==25){q=vec3(.012,.013,.016)+uAmbT*.02;A=min(1.,vT.x*1.5)*clamp((1.-abs(vT.y))/max(fwidth(vT.y),1e-4),0.,1.);Rk=0.;}/* провод: без раннего выхода, он дорог при сборке */
#endif
 O=vec4(q,min(A,1.-min(Rk,.95)));
#endif
}
