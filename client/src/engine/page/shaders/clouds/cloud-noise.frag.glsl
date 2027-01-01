in vec2 vU;out vec4 O;uniform float uZ;
uvec3 pc(uvec3 v){v=v*1664525u+1013904223u;v.x+=v.y*v.z;v.y+=v.z*v.x;v.z+=v.x*v.y;v^=v>>16u;v.x+=v.y*v.z;v.y+=v.z*v.x;v.z+=v.x*v.y;return v;}
vec3 h3(ivec3 p,int f,uint s){p=((p%ivec3(f))+f)%ivec3(f);return vec3(pc(uvec3(p)+s*37u))/4294967295.;}
float pn(vec3 p,int f,uint s){p*=float(f);ivec3 i=ivec3(floor(p));vec3 t=fract(p),w=t*t*t*(t*(t*6.-15.)+10.);float r=0.;for(int k=0;k<8;k++){ivec3 o=ivec3(k&1,(k>>1)&1,k>>2);vec3 g=h3(i+o,f,s)*2.-1.,q=mix(1.-w,w,vec3(o));r+=dot(normalize(g+1e-4),t-vec3(o))*q.x*q.y*q.z;}return r;}
float wo(vec3 p,int f,uint s){p*=float(f);ivec3 i=ivec3(floor(p));vec3 t=fract(p);float r=1.;for(int x=-1;x<2;x++)for(int y=-1;y<2;y++)for(int z=-1;z<2;z++){vec3 o=vec3(x,y,z),q=o+h3(i+ivec3(x,y,z),f,s)-t;r=min(r,dot(q,q));}return 1.-sqrt(r);}
void main(){vec3 p=vec3(vU,uZ);float a=0.,m=.5;for(int i=0;i<5;i++){a+=pn(p,4<<i,3u)*m;m*=.5;}a=clamp(a*1.25+.5,0.,1.);
 float w1=wo(p,4,1u),w2=wo(p,8,2u),w3=wo(p,16,5u),w4=wo(p,28,7u),lo=w1*.625+w2*.25+w3*.125,hi=w2*.5+w3*.32+w4*.18;
 float b=pn(p+.31,3,11u)*.5+pn(p,6,12u)*.3+pn(p,12,13u)*.2;O=vec4(clamp((a-(lo-1.))/(2.-lo),0.,1.),hi,clamp(b*1.4+.5,0.,1.),lo);}
