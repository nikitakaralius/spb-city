// фрагментный шейдер всех материалов метро и освещения
precision highp float;precision highp int;uniform int uI;in vec3 vP,vN,vL;in vec4 vK;in vec2 vT;flat in int vM;out vec4 O;uniform vec3 uCam,uCa,uCb;uniform sampler2D uRf,uSg,uEx,uLn;uniform vec2 uRes;uniform vec3 uSun,uSunC,uAmbT,uAmbB,uZen,uHor;uniform float uNight,uWinter,uOut;uniform float uRon,uClip,uIn,uGl,uSh,uGls,uOne;uniform vec4 uPt;uniform vec3 uFc,uAc,uVa,uWf,uRb;uniform sampler2D uEn,uMd,uPn;
float h2(vec2 p){p=fract(p*vec2(.1031,.103));p+=dot(p,p.yx+33.33);return fract((p.x+p.y)*p.x*1.7);}
float n2(vec2 p){vec2 i=floor(p),f=fract(p);f=f*f*(3.-2.*f);return mix(mix(h2(i),h2(i+vec2(1,0)),f.x),mix(h2(i+vec2(0,1)),h2(i+vec2(1,1)),f.x),f.y);}
float fb(vec2 p){float r=0.;vec4 s=vec4(1.,2.1,4.3,8.7),o=vec4(0.,7.,3.,0.),w=vec4(.5,.27,.15,.08);for(int i=0;i<4+uI;i++){r+=n2(p*s.x+o.x)*w.x;s=s.yzwx;o=o.yzwx;w=w.yzwx;}return r;}
vec3 marble(vec3 c,vec2 q,float k){float w=fb(q*.9),v=abs(fb(q*1.6+w*2.4)-.5);return c*(.8+.36*w)+mix(vec3(.5),c,.5)*smoothstep(.04,.0,v)*k*w;}
const vec3 W=vec3(1.,.86,.66);
// смальта: кубики s метров, цвет чуть гуляет, издали сливаются
vec3 smalt(vec3 c,vec2 q,float s,float d){vec2 i=floor(q/s),f=abs(fract(q/s)-.5);float r=h2(i),k=smoothstep(.0009,.004,s/max(d,.5)*.06);vec3 a=c*(.62+.8*r)+.03*step(.93,r);return mix(c,a*mix(.45,1.,smoothstep(.49,.4,max(f.x,f.y))),k);}
vec3 lin(vec3 c){return pow(c,vec3(2.2));}
vec3 skyc(vec3 d){float s=max(dot(d,uSun),0.),y=max(d.y,0.);vec3 c=mix(uHor,uZen,pow(y,.42));c+=uSunC*(.05*pow(s,6.)+.22*pow(s,60.))+uSunC*8.*smoothstep(.9996,.9998,s)*step(uNight,.5);
 vec2 p=d.xz/(y+.12)*1.4;float f=fb(p+fb(p*2.)*.4);c=mix(c,uHor*.8+uAmbT*.3+uSunC*.12,smoothstep(.48,.72,f)*.8*smoothstep(.02,.2,y));
 // дома на горизонте, перед ними деревья
 float a=atan(d.x,d.z)*57.3;for(int i=0;i<2;i++){float w=i==0?5.2:7.7,k=floor(a/w+float(i)*.4),r=h2(vec2(k,3.+float(i))),hh=(i==0?.05:.028)+(i==0?.09:.055)*r*r;float u=fract(a/w+float(i)*.4);if(d.y<hh&&u>.06*r){vec3 q=mix(vec3(.5,.48,.45),vec3(.5,.36,.27),step(.7,fract(r*9.)));q=q*(uAmbT*.55+uSunC*.16*(.6+.4*fract(r*5.)));vec2 g=vec2(u*w*3.2,d.y*230./(i==0?1.:.7));vec2 e=abs(fract(g)-.5);float wi=step(e.x,.24)*step(e.y,.26);q*=1.-.5*wi*(1.-uNight);q+=wi*uNight*step(.62,h2(floor(g)+k*7.))*vec3(.75,.5,.24)*.8;c=mix(q,uHor,i==0?.5:.32);}}
 float t=.012+.02*fb(vec2(a*.55,1.))+.006*n2(vec2(a*3.,2.));if(d.y<t){vec3 q=mix(vec3(.05,.08,.03),vec3(.07,.065,.06),uWinter)*(uAmbT+uSunC*.3);c=mix(q,uHor,.22);}
 return c;}
void main(){if(uClip>.5&&vP.y<.012)discard;vec3 V=normalize(uCam-vP),N=normalize(vN);if(dot(N,V)<0.)N=-N;vec3 c=vK.rgb;float gl=.0,az=abs(vP.z),d=length(uCam-vP);int m=vM;if(uPt.w>1.5&&(m==4||m==13)&&abs(vL.x)<1.12&&vL.y>4.8&&(vL.y<6.58||abs(vL.x)<.06&&abs(mod(vP.z,6.)-3.)<.3)&&az<60.)discard;vec3 Q=vP;Q.x+=sign(Q.x)*uSh;
 if(m==4){O=vec4(c*uGl*(uOut>.5?mix(.22,.8,uNight):1.),1);return;}if(m==21&&c.r>.5){O=vec4(c*3.2,1);return;}
 vec3 em=vec3(0);vec3 sk=uHor;
 if(m==30||m==34){sk=skyc(normalize(m==30?vP-uCam:reflect(-V,N)+vec3(0,.1,0)));if(m==30){O=vec4(sk,1);return;}}

 vec3 mb=uCb;{vec2 a=vec2(vT.x+vL.x*3.,vT.y*.7+vL.z);float k=0.;if(m==1){a=vT+floor(vT/vec2(1.5,1.1))*3.7;k=.12;mb=uCa;}
  else if(m==14||m==15){k=.5;if(uPt.y>3.5&&uPt.y<4.5){if(vL.y<1.05){mb=uRb;a=vec2(vL.z,vL.y)*1.3;k=.35;}}else if(uPt.y>5.5&&abs(fract((vL.z+60.)/6.)-.5)*6.<.66&&abs(vN.x)>.6){mb=uRb;a=vec2(vL.z,vL.y)*1.4;k=.3;}}
  if(k>0.)mb=marble(mb,a,k);}
 if(m==1){vec2 q=vT;vec2 t=vec2(1.5,1.1),f=fract(q/t),e=min(f,1.-f)*t;vec2 id=floor(q/t);c=mb;c*=mix(.72,1.,smoothstep(.004,.012+d*.0006,min(e.x,e.y)));c*=.93+.12*h2(id);gl=.35;
  if(uPt.x>.5&&uPt.x<1.5){vec2 g=vec2(vT.x/2.4,vL.y);float a=abs(fract(g.x)-.5)*2.;c=smalt(uCa*(.7+.6*a),vT,.035,d);c*=mix(.6,1.,smoothstep(0.,.03,a));gl=.7;}
  else if(uPt.x>1.5&&uPt.x<2.5){if(vL.y<1.12){vec2 u=abs(fract(vT/.15)-.5);c=vec3(.028,.027,.028)*mix(1.8,1.,smoothstep(.49,.45,max(u.x,u.y)));gl=.9;}}
  else if(uPt.x>3.5&&uPt.x<4.5){if(vL.y>2.55&&vL.y<3.2){vec2 g=vec2(vT.x/.62,(vL.y-2.875)/.62);float s=abs(g.y-.24*sin(g.x*3.1416)),k=length(vec2(fract(g.x)-.5,g.y+.24*sign(fract(g.x*.5)-.5)))-.03*cos(atan(g.y+.24*sign(fract(g.x*.5)-.5),fract(g.x)-.5)*5.);vec3 a=uWf;if(s<.05)a=vec3(.08,.2,.07);if(k<.17)a=mix(vec3(.5,.06,.04),vec3(.1,.2,.45),step(.5,fract(floor(g.x)*.5)));if(k<.06)a=vec3(.7,.62,.4);c=smalt(a,vT,.025,d);gl=.7;}}
  else if(uPt.x>4.5){float s=fract(vT.x/.16);c=uCa*(.55+.75*sin(s*3.1416))*(.9+.2*h2(floor(vec2(vT.x/.16,vL.y/.4))));c*=mix(.7,1.,smoothstep(0.,.02,abs(fract(vL.y/.4)-.5)*.4));gl=.6;}
  else if(uPt.x>2.5&&vL.y>2.5){c=smalt(uWf*mix(.85,1.25,n2(vT*.8)),vT,.03,d);gl=.7;}}
 else if(m==2){vec2 q=vT;vec2 t=vec2(1.),f=fract(q/t),e=min(f,1.-f);vec2 id=floor(q/t);float ax=abs(q.x),fm=uPt.z;bool dk=fm<.5&&abs(ax-3.)<.5||ax>8.96;vec3 a=dk?uAc:uFc*mix(.87,1.13,h2(id));if(fm<.5&&!dk&&mod(id.y,6.)==0.)a=uPt.w>.5?mix(uFc,uAc,.45):uCb*.55;
  if(fm>.5&&ax<8.96){if(fm<1.5){if(ax>2.45){a=uAc*mix(.88,1.12,h2(id));if(ax<2.95){float s=(ax-2.45)/.5,z=abs(fract(q.y/.5)-.5)*2.;a=s<.12||s>.9?vec3(.62,.6,.56):z>s?vec3(.03):vec3(.62,.6,.56);e=vec2(.5);}}}
   else if(fm<2.5){vec2 g=abs(fract(vec2(q.x/3.+.5,q.y/3.))-.5);if(max(g.x,g.y)<.27)a=uAc*mix(.85,1.15,h2(id));}
   else if(fm>3.5&&fm<4.5){float w=abs(fract((q.y+ax*1.4)/2.)-.5);if(ax>2.6&&ax<3.5&&w<.13)a=uAc;vec2 r=vec2(q.x,mod(q.y+18.,36.)-18.);float R=length(r),an=atan(r.y,r.x);if(R<2.3){a=vec3(.2,.035,.03);float k8=abs(fract(an/6.2832*8.+.5)-.5)*2.,k4=abs(fract(an/6.2832*4.+.5)-.5)*2.;if(R<1.25*(1.-k8)+.25)a=vec3(.08);if(R<2.05*pow(1.-k4,1.6)+.2)a=fract(an/6.2832*4.)<.5?uAc*1.25:uAc*.7;if(R>2.1)a=uAc;e=vec2(.5);}}
   else if(fm>4.5){if(ax<.12&&fract(q.y/4.)<.6||abs(ax-3.2)<.07)a=uAc;if(ax>1.&&ax<2.6&&abs(fract(q.y/20.)-.5)<.1&&fract(ax*2.5)<.5)a=uAc;}}c=a*(.75+.5*n2(q*38.)*n2(q*21.))*mix(.6,1.,smoothstep(.002,.006+d*.0005,min(e.x,e.y)));gl=.8;if(uOut>.5){c=(dk?vec3(.2,.19,.18):vec3(.36,.345,.32))*(.82+.3*n2(q*9.)*n2(q*31.))*(.93+.12*h2(id))*mix(.72,1.,smoothstep(.002,.008+d*.0005,min(e.x,e.y)));gl=.12;}}
 else if(m==3){c=uVa;vec2 q=vec2(fract(vT.x/6.)*6.,vT.y);c*=.94+.08*n2(q*3.);}
 else if(m==14||m==15){c=mb;if(m==15){float s=abs(fract(vT.x/3.1416*8.)-.5);c*=.72+.28*smoothstep(.5,.3,s);if(uGls>.5){vec2 q=vec2(vT.x*2.2+vT.y*1.6,vT.y*2.6);vec2 f=fract(q)-.5;float k=smoothstep(.46,.3,max(abs(f.x),abs(f.y))),h=h2(floor(q));vec3 e=normalize(uCam-vP);float sp=pow(max(0.,sin(dot(e,vec3(37.,53.,41.))+h*40.)),10.);c=mix(vec3(.2,.26,.27),vec3(.62,.72,.73),k)*(.6+.5*h)+sp*k*vec3(1.6,1.5,1.3);}}gl=.7;if(uPt.y>1.5){float y=vL.y;
  if(uPt.y<2.5){c=uCb*(.75+.3*n2(vec2(vL.z*30.,y*2.)));c*=mix(.45,1.,smoothstep(.0,.012,abs(fract(y/.92)-.5)));m=13;}
  else if(uPt.y<3.5){vec2 q=vec2(abs(vN.x)>.6?vL.z:vL.x,y),t=vec2(.62,.3);q.x+=floor(q.y/t.y)*.31;vec2 id=floor(q/t),e=min(fract(q/t),1.-fract(q/t))*t;float r=h2(id);c=uCb*(.72+.5*r)*(.7+.6*fb(q*vec2(7.,9.)+r*9.));c*=mix(.45,1.,smoothstep(.0,.022,min(e.x,e.y)));gl=.05;}
  else if(uPt.y<4.5){if(y<1.05)c=mb;else{c=vec3(.66,.64,.6);gl=.15;}if(abs(y-1.09)<.05)c=vec3(.7,.68,.63);}
  else if(uPt.y>5.5){float z=abs(fract((vL.z+60.)/6.)-.5)*6.;if(z<.66&&abs(vN.x)>.6)c=mb;if(abs(z-.69)<.04)c=vec3(.62,.6,.55);}
  else{c=uCb;gl=.12;if(y<1.25){float s=abs(fract((abs(vN.x)>.6?vL.z:vL.x)/.11)-.5);c=vec3(.5,.51,.53)*(.5+.9*smoothstep(.45,.1,s));gl=1.;}}}}
 else if(m==36){vec2 z=vK.rg,g=vT;int k=int(vK.a+.5);if(k==0){vec2 s=z/.036,i=floor(vT*s);float w=smoothstep(26.,9.,d),r=h2(i);g=mix(vT,(i+.5)/s,step(.01,w));c=lin(texture(uEn,g).rgb);vec2 f=abs(fract(vT*s)-.5);c=mix(c,c*(.7+.6*r)*mix(.5,1.,smoothstep(.49,.4,max(f.x,f.y))),w);gl=.5;}
  else{c=lin(texture(uEn,vT).rgb);if(k==1){c*=.94+.12*n2(vT*z*40.);c*=1.35;}else if(k==2){O=vec4(c*2.6+.004,1);return;}else{float l=c.g;vec2 o=vec2(.003,.004);float a=lin(texture(uEn,vT+vec2(o.x,0)).rgb).g-l,b=lin(texture(uEn,vT+vec2(0,o.y)).rgb).g-l;N=normalize(N+vec3(-a,-b,0)*3.);c=uCb*(.75+.7*l);}}}
 else if(m==37){vec4 t=texture(uMd,vT);if(t.a<.5)discard;vec3 x=lin(t.rgb);if(vK.r+vK.g+vK.b>2.9){c=x*1.15;gl=.4;}else{c=vK.rgb*(.12+1.15*x.g);gl=.6;}}
 else if(m==38){c=lin(texture(uPn,vT).rgb)*.95;c*=mix(.72,1.,smoothstep(.0,.004,abs(fract(vL.z/.9)-.5)*.9));gl=.6;}
 else if(m==39){float i=floor(vT.x/1.2),r=h2(vec2(i,3.)),y=vT.y;vec3 a=mix(vec3(.9,.32,.08),vec3(.95,.72,.25),fract(r*7.));if(fract(r*3.)>.6)a=vec3(.16,.42,.75);if(fract(r*13.)>.75)a=vec3(.75,.1,.08);float l=min(abs(fract(vT.x/1.2)-.0),1.-fract(vT.x/1.2));a*=.7+.5*n2(vec2(vT.x*2.,y*3.));if(abs(y-.4-.3*r)<.02)a*=.2;O=vec4(l<.03?vec3(.05):a*1.5,1);return;}
 else if(m==13){gl=1.;}
 else if(m==31){float a=fb(vP.xz*.35);c=mix(vec3(.05,.076,.021),vec3(.11,.115,.045),a)*(.6+.8*n2(vP.xz*5.));c=mix(c,vec3(.7,.76,.85)*(.85+.2*a),uWinter);}
 else if(m==32){vec2 q=vec2(vP.z*.0+vL.z,vP.y);c*=.8+.35*fb(q*vec2(.7,1.6));c*=.72+.28*smoothstep(-1.4,-.7,vP.y);if(uWinter>.5&&N.y>.7)c=vec3(.72,.78,.86);}
 else if(m==35){c*=.7+.4*n2(vP.zy*vec2(.8,2.));c*=mix(.55,1.,smoothstep(.0,.05,abs(fract(vP.z/2.)-.5)));}
 else if(m==33){float r=abs(fract(vT.x/.3)-.5);c*=.7+.4*smoothstep(.06,.14,r);}
 else if(m==34){gl=1.;c+=sk*.12*(1.-uNight)+uNight*vec3(.5,.38,.22);}
 else if(m==9){float r=abs(fract(vT.x/1.)-.5);c*=.6+.6*smoothstep(.44,.36,r);c*=.75+.5*fb(vec2(vT.x*.7,vT.y*1.3));}
 else if(m==18){float r=abs(fract(vT.x/3.)-.5)*3.;c=vec3(.56,.52,.45)*mix(.72,1.,smoothstep(.0,.05,abs(r-1.42)));c*=.9+.15*n2(vT*2.);}
 else if(m==11){c*=.7+.6*n2(vec2(vT.x*1.2,vT.y*26.+n2(vT*2.)*3.));gl=.45;}
 else if(m==10){float s=abs(fract(vT.x/.045)-.5);c*=mix(1.,.45+.9*smoothstep(.12,.3,s),smoothstep(14.,4.,d));if(vT.x<.05||vT.x>1.15||vT.y>.39&&vN.y>.5)c=vec3(.5,.36,.04);gl=.3;}
 else if(m==5){gl=.6;}
 else if(m==6||m==23){gl=.5;}
 else if(m==8){vec4 t=texture(uSg,vT);if(t.a<.35)discard;c=vK.a>.5?vec3(.9,.75,.4):vec3(.16,.09,.03);gl=1.;}
 else if(m==17){vec4 t=texture(uEx,vT);O=vec4(t.rgb*2.2+.004,1);return;}
 else if(m==25){O=vec4(texture(uLn,vT).rgb*1.1,1);return;}
 vec3 L=vec3(0),Sp=vec3(0),RV=reflect(-V,N);
 if(m==20||m==22||m==24){L=W*vec3(1.,1.04,1.12)*(.6+.32*N.y+.25*max(0.,1.-abs(vL.y-2.2)));if(N.y<-.5&&vL.y>1.9)L=W*1.1;if(m==22)c*=.8+.3*n2(vT*9.);}
 else if(uOut>.5){float un=step(abs(vP.x),14.55)*step(az,60.25)*step(vP.y,5.05),op=mix(1.,.52+.48*smoothstep(3.,14.,abs(vP.x)),un);op=max(op,un*smoothstep(48.,60.,az)*.7);
   float vis=step(.02,uSun.y);if(un>.5){vec2 h=vP.xz+uSun.xz*(5.-vP.y)/max(uSun.y,.02);vis*=max(smoothstep(14.3,14.9,abs(h.x)),smoothstep(60.,60.8,abs(h.y)));}
   L=mix(uAmbB,uAmbT,N.y*.5+.5)*op+uSunC*(un*max(uSun.y,0.)*vec3(.13,.105,.08))+uSunC*max(dot(N,uSun),0.)*vis;Sp=uSunC*pow(max(dot(RV,uSun),0.),70.)*vis*.6;
   float pw=.14+.95*uNight;if(un>.5&&vP.y>-.4)for(int s=-1;s<=1;s+=2)for(int i=0;i<=1;i++){float z=(floor((vP.z+60.)/6.-.5)+float(i))*6.-54.-3.+3.;for(int k=0;k<2;k++){vec3 l=vec3(float(s)*(k==0?3.:8.1),4.7,z)-vP;float q=dot(l,l);l/=sqrt(q);L+=W*(max(dot(N,l),0.)*.75+.12)*3.4/(q+4.)*pw;Sp+=W*pow(max(dot(RV,l),0.),90.)*pw;}}
   else if(uNight>.2)for(int i=0;i<2;i++){vec3 l=vec3(sign(vP.x)*13.8,8.3,(82.+24.*float(i))*sign(vP.z))-vP;float q=dot(l,l);l/=sqrt(q);L+=vec3(1.,.72,.42)*(max(dot(N,l),0.)*.8+.1)*26./(q+12.)*uNight;}
   if(az>127.8&&vP.y<3.45&&abs(abs(vP.x)-11.5)<2.95){float k=exp(-(az-127.8)*.22)*.7;vec3 l=vec3(sign(vP.x)*14.,2.3,sign(vP.z)*(133.+10.*floor((az-128.)/10.)))-vP;float q=dot(l,l);L=L*k+W*(.05+.9/(q+1.5));Sp*=k;}
   if(m==9||m==5||m==32){}L*=1.;}
 else if((m!=9&&az<64.&&vP.y>-.4||az<59.9)&&(uSh<1.||abs(vP.x)<5.78)){float hz=1.-smoothstep(61.,70.,az)*.3;L=W*(.34+.13*N.y)*hz;for(int i=-1;i<=1;i++){vec3 l=vec3(0.,4.95,(floor((vP.z+60.)/6.)+float(i))*6.-57.)-vP;float q=dot(l,l),r=sqrt(q);l/=r;L+=W*(max(dot(N,l),0.)*.75+.12)*5.5/(q+4.);Sp+=W*pow(max(dot(RV,l),0.),90.)*1.6;}
   if(uOne>.5)for(int i=-1;i<2;i+=2){vec2 l=vec2(float(i)*12.4,3.9)-vP.xy;float r=length(l);l/=r;L+=W*(max(dot(N.xy,l),0.)*.8+.12)*2.3/(r*.8+1.3);vec2 rv=normalize(RV.xy+1e-4);Sp+=W*pow(max(dot(rv,l),0.),120.)*length(RV.xy)*.6;}else{
   vec2 l=vec2(sign(Q.x)*8.4,5.2)-Q.xy;float r=length(l);l/=r;L+=W*(max(dot(N.xy,l),0.)*.8+.1)*2.1/(r+1.1)*step(4.,abs(Q.x));vec2 rv=normalize(RV.xy+1e-4);Sp+=W*pow(max(dot(rv,l),0.),120.)*step(5.,abs(Q.x))*length(RV.xy);}if(vP.y<-.02)L*=.35;}
 else if(abs(vP.x)<5.5&&vP.z>0.){float s=vP.z-64.,y=vP.y-max(s,0.)*ESCALATOR_SLOPE;L=W*(.3+.1*N.y);for(int i=0;i<8;i++){float j=floor((s-2.)/5.5)+float(i>>1)-1.;if(j<0.)continue;vec3 l=vec3((i&1)==0?-1.3:1.3,2.3+(j*5.5+2.)*ESCALATOR_SLOPE,66.+j*5.5)-vP;float q=dot(l,l),r=sqrt(q);l/=r;L+=W*(max(dot(N,l),0.)*.7+.15)*2.4/(q+1.8)*smoothstep(121.,60.,q);Sp+=W*pow(max(dot(RV,l),0.),50.)*.7;}}
 else{L=vec3(.012);vec3 l=vec3(sign(Q.x)*13.,2.4,(floor(az/10.)*10.+5.)*sign(vP.z))-Q;float q=dot(l,l),r=sqrt(q);l/=r;L+=W*(max(dot(N,l),0.)+.12)*2.1/(q+.8);L*=exp(-max(d-70.,0.)*.02);if(az<66.&&(uSh<1.||az>60.))L+=W*.12*(66.-az)/6.;}
 if((m==6||m==23)&&uIn<.5)L+=W*.05;
 float fr=.04+.5*pow(1.-max(dot(N,V),0.),5.);if(m==13||m==8){c*=1.15;O=vec4(c*L*.75+c*Sp*3.+c*W*.25*(.5+.5*RV.y),1);return;}
 vec3 o=c*L+Sp*gl*(.05+fr*.6);
 if(m==2&&uRon>.5&&uOut<.5){vec2 u=gl_FragCoord.xy/uRes;u.y=1.-u.y;u+=(vec2(n2(vP.xz*7.),n2(vP.xz*7.+9.))-.5)*.004;vec3 r=texture(uRf,u).rgb;o+=min(r,vec3(4.))*(.09+.55*pow(1.-max(dot(N,V),0.),4.));}
 if(uOut>.5&&d>60.&&az<127.7)o=mix(o,uHor,min(.55,(d-60.)*.0018));O=vec4(o,1);}
