"""Discrete work balance of the isolated two-mass Maxwell substep.
Does not prove passivity of the hammer, board or the complete instrument.
"""
import numpy as np
for dtype in (np.float32,np.float64):
    for us in (22,46,79,125):
        err=inc=momentum=0.
        for fs in (44100,48000,88200,96000,176400,192000,384000):
            tau=dtype(us*1e-6)
            dt=dtype(1/fs)
            a=dtype(.5)*dt/tau
            r=dtype(-np.expm1(-1.5*7/fs)/(1.5/fs))
            v,b,z=np.indices((17,17,17),dtype=dtype)/8-1
            u=(z+a*(v-b))/(1+a*(1+dtype(.75)*dt*r))
            j=dt*r*u
            def e(v,b,z):return dtype(.5)*(v*v+2*b*b+tau*r*z*z)
            change=e(v-j,b+j/2,2*u-z)-e(v,b,z)
            err=max(err,np.max(abs(change+dt*r*u*u)))
            inc=max(inc,np.max(change))
            momentum=max(momentum,np.max(abs((v-j)+2*(b+j/2)-(v+2*b))))
        print(dtype.__name__,us,err,inc,momentum)
        assert err < (1e-6 if dtype==np.float32 else 1e-14)
