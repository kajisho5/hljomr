from analyze88 import *
from pathlib import Path

# Confirm channel order, Fourier ratios and alignment using an in-memory test fixture.
def verify_metrics():
    t=np.arange(STEP)/FS
    k=69
    signal=np.zeros((STEP,2))
    for c in range(2):
        phase=c*np.pi/3
        for mult,amp in [(1,1),(2,.5),(3,.25)]:
            signal[:,c]+=.2*amp*np.sin(2*np.pi*440*mult*t+phase)
    signal[76800:]*=.1
    # For a single note fixture expose data at offset (69 - 21) * STEP without an allocation.
    class Segment:
        def __getitem__(self,s):
            t=(69-21)*STEP
            if s.start < t: return np.zeros((4800,2))
            return signal[s.start-t:s.stop-t]
    r=measure_note(Segment(),k-21,0,"probe")
    for key,target,tol in [('H1_Hz',440,.02),('H2_H1_band_dB',-6.0206,.02),
                             ('H3_H1_band_dB',-12.0412,.02),
                             ('H1_phase_R_minus_L_deg',60,.02),
                             ('H1_mono_loss_dB',-1.2494,.02),
                             ('side_mid_dB',-4.7712,.04),('release_450ms_vs_pre_dB',-20,.1)]:
        assert abs(r[key]-target)<tol,(key,r[key])
    print("metric fixtures OK")


if __name__ == "__main__":
    verify_metrics()
