// вершины общих сеток
in vec4 aP;in vec4 aN;in vec4 aK;in vec2 aT;uniform mat4 modelMatrix,uVP,uMat;uniform float uS;uniform vec2 uRes;
out vec3 vP,vN;out vec4 vK;out vec2 vT;flat out int vM;
#ifdef LM
in vec4 aO;out float vO;
#endif
void main(){vec4 w=uMat*vec4(aP.xyz*uS,1);
#ifdef LM
 int l_=uMat[0][0]>2.?int(aP.w+.5):0;w.xyz+=vec3(l_>>6&7,l_>>9&7,l_>>12&7)*uS; // общий кусок грубых (lmfar.js): младшие биты места
#endif
 vP=w.xyz+modelMatrix[3].xyz;vN=normalize(mat3(uMat)*aN.xyz);vK=aK/255.;vT=aT*uS;int m_=int(aP.w+.5);vM=m_&63;if(vM==25){vec3 w_=vP-uCam;float ds=length(w_),hw=max(.016,ds*.0008);
 hw=max(.016,ds*1.04/max(uRes.y,300.));vT=vec2(.032/hw*smoothstep(420.,200.,ds),sign(aT.y));/* компьютер: полоса в две точки со скатом к краям, краску даёт доля провода в ней — без лесенки и без пунктира */
 vP+=normalize(cross(normalize(aN.xyz),w_))*hw*sign(aT.y);}if((vM==29||vM==34&&aK.b<111.)&&uWinter>.5||(vM==30||vM==31)&&uWinter<.5||vM==32&&uNight<.5)vP=uCam;gl_Position=uVP*vec4(vP,1);if(vM==18)gl_Position.z-=1e-6*gl_Position.w; // стёкла моделей не спорят со стеной издалека
#ifdef DECAL
 gl_Position.z-=.00002*gl_Position.w+.0004;
#endif
#ifdef LM
 vO=1.-aO.x-(uMat[0][0]>2.?0.:float((m_>>6)&255)/255.); // на телефоне затенение лежит в старших битах материала (lmcell.js)
 // от камеры, а не от нуля города: за километр от центра float терял сантиметры, и накладки спорили со стеной
 gl_Position=uVP*vec4(vP-uCam,0)+uVP*vec4(uCam,1);if(vM==18)gl_Position.z-=1e-6*gl_Position.w+1e-4;
#endif
}
