// Up to eight equivalent strings / modal bridge and panel / support. All parameters illustrative.
#include <cmath>
#include <algorithm>
using namespace std;
constexpr double pi=3.141592653589793;
struct Osc{
 double x=0,v=0,w=0,m=1,d=0,c=0,h=0,b=0;
 void tick(double F,double dt,double loss=0){
  v=(v+dt*(F/m-w*w*x))/(1+2*dt*(d+loss));x+=dt*v;
 }
};
extern "C" void run(int M,double *keys,double *p,double *out,int n,int subdiv){
 // q in m, v in m/s. Modal coupling via symmetric cross-stiffness.
 constexpr int K=14,J=9;
 Osc s[8][K],bd[J],base; double dt=1./(48000*subdiv);
 double freqs[]={108,181,242,288,371,481,565,765,1140};
 for(int j=0;j<J;j++){
  bd[j].w=2*pi*freqs[j];bd[j].m=1.25+.08*j;bd[j].d=bd[j].w*.022;
  bd[j].c=cos(j*1.91+.4);
 }
 double mount=p[16]*p[17]/p[18]; // effective support stiffness, not a measured leg
 double kb=1./(1./mount+1./p[19]+1./p[20]);
 base.m=p[21];base.w=2*pi*p[22];base.d=p[23];
 for(int a=0;a<M;a++){
  double f=440*pow(2.,(keys[5*a]-69)/12.), L=.68*pow(261.6256/f,.73);
  double T=720, mass=T/(8*f*f*L);
  for(int j=1;j<=K;j++){
   auto &r=s[a][j-1];r.m=mass;r.w=2*pi*f*j*sqrt((1+.00018*j*j)/1.00018);
   r.d=.60+.007*j*j+.00005*r.w;
   r.h=sin(pi*j*(.122+.002*keys[5*a+4]))*exp(-.00065*j*j);
   r.c=p[7]*T*pi*j/L*(j%2?1:-1);
   r.b=pow(sin(pi*j*p[9]),2);
  }
 }
 double pos[8]={},speed[8]={},env[8]={1,1,1,1,1,1,1,1},ped=0;bool latch[8]={},latched=false;
 double contact[8][J];
 for(int a=0;a<M;a++)for(int j=0;j<J;j++)contact[a][j]=cos(.58+j*(1.12+.002*(keys[5*a]-48)));
 for(int i=0;i<n*subdiv;i++){
   double t=i*dt;
   double target=(t>=p[11]&&t<p[12])||(t>=p[13]&&t<p[14])?p[10]:0;
   double old=ped;ped+=clamp(target-ped,-dt/p[15],dt/p[8]);
   double travel=(ped-old)/dt;
   double mech=p[24]*(.07*travel+((ped==target&&old!=ped)?copysign(0.004/dt,travel):0));
   double F[J]={}, y[8]={},force[8]={};
   for(int a=0;a<M;a++){
     double start=keys[5*a+1],end=keys[5*a+2],u=t-start;
     bool held=t>=start-.012&&t<end;
     if(!latched&&t>=p[25])latch[a]=held;
     if(t>=p[26])latch[a]=false;
     double lift=held||latch[a]||keys[5*a]>=89?1.:clamp((ped-.12)/.75,0.,1.);
     env[a]+=clamp((1-lift)-env[a],-dt/.007,dt/.018);
     double xb=0,xh=0;
     for(int j=0;j<J;j++)xb+=contact[a][j]*bd[j].x;
     for(auto &r:s[a])xh+=r.h*r.x*(1-.23*p[29]);
     double hit=keys[5*a+3];
     if(hit>0&&i>=int(llround(start/dt))&&u<.012){
       if(i==int(llround(start/dt))) {speed[a]=hit;pos[a]=-.00035;}
       force[a]=p[28]?hit*18*pow(sin(pi*clamp(u/.0016,0.,1.)),2):
        1.6e9*(1-.43*p[29])*pow(max(0.,pos[a]-xh),2.45);
       speed[a]-=dt*force[a]/.009;pos[a]+=dt*speed[a];
     }
     double z=0,fb=0;
     for(auto &r:s[a]){
       fb+=r.c*r.x;
       r.tick(r.h*force[a]*(1-.23*p[29])+r.c*xb,dt,
              p[30]*(1-.6*p[31])*env[a]*env[a]*(.18+r.b));
       z+=r.h*r.v;
     }
     y[a]=z;
     for(int j=0;j<J;j++)F[j]+=contact[a][j]*fb;
   }
   if(t>=p[25])latched=true;
   double frame=0;for(auto &r:bd)frame+=r.x*r.c*.17;
   double mountF=kb*(frame-base.x);
   base.tick(mountF+p[32]*mech,dt);
   double v=0;
   for(int j=0;j<J;j++){auto &r=bd[j];r.tick(F[j]-mountF*.17*r.c,dt);v+=r.v*cos(j*.85);}
   if(i%subdiv==subdiv-1){
     double *o=out+8*(i/subdiv);o[0]=v;o[1]=y[0];o[2]=y[1];o[3]=force[0];o[4]=force[1];
     o[5]=base.v;o[6]=mech;o[7]=ped;
   }
 }
}
