// Standalone reference renderer, for GCC or FTLC. Not loaded by the audio thread.
#include <cstdio>
#include <cstdlib>
#include <cmath>
#include <chrono>
extern "C" void run(int,double*,double*,double*,int,int);
static constexpr int frames=40800;
static double out[frames*8];
int main(int argc,char**argv) {
  if(argc<3 || argc>4) return 2;
  FILE *in=std::fopen(argv[1],"rb");
  if(!in)return 3;
  unsigned int h[4];double keys[40],p[33];
  if(std::fread(h,sizeof(unsigned int),4,in)!=4 || h[0]!=48000||h[1]!=frames||h[2]<2||h[2]>8||h[3]!=4
     ||std::fread(keys,sizeof(double),h[2]*5,in)!=h[2]*5||std::fread(p,sizeof(double),33,in)!=33)return 4;
  std::fclose(in);
  int repeats=argc==4?std::atoi(argv[3]):1;
  if(repeats<1||repeats>50)return 5;
  run(h[2],keys,p,out,frames,4);
  for (int j=0;j<repeats;++j) {
    auto start=std::chrono::steady_clock::now();
    run(h[2],keys,p,out,frames,4);
    double ms=std::chrono::duration<double,std::milli>(std::chrono::steady_clock::now()-start).count();
    std::printf("%.6f\n",ms);
  }
  for(double x:out)if(!std::isfinite(x))return 6;
  FILE *f=std::fopen(argv[2],"wb");if(!f)return 7;
  if(std::fwrite(out,sizeof(double),8*frames,f)!=8*frames)return 8;
  return std::fclose(f)!=0?9:0;
}
