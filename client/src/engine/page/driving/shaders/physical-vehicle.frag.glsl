in vec3 vP,vN,vPaint,vLight;
in float vGloss;
out vec4 O;
void main(){
#ifdef DEPTH
  O=vec4(1.);
#else
  vec3 n=normalize(vN),eye=normalize(uCam-vP);
  vec3 col=lit(vPaint,n,vP,1.,1.);
  if(vGloss>0.){
    float edge=pow(1.-clamp(dot(n,eye),0.,1.),4.);
    col=mix(col,env(reflect(-eye,n)),vGloss*(.48+edge));
  }
  if(vGloss>.3){
    float facing=abs(dot(n,eye));
    float edge=pow(1.-clamp(facing,0.,1.),3.);
    vec3 pane=mix(vec3(.095,.19,.25),env(reflect(-eye,n)),.37+.36*edge);
    O=vec4(pane,.215+.33*edge);
  }else O=vec4(col+vLight,1.);
#endif
}
