import sys
import numpy as np
from spectra import render, measure

notes = [(k,115) for k in (36,60,84,90,96,100,108)]
print("omit,key,upper_db,h2_db,h3_6_db")
for i in range(10):
    for (k,_), x in zip(notes,render(sys.argv[1],i,notes)):
        r = measure(x.sum(-1).astype(float),48000,k)
        print(i,k,*r[3:6],sep=",")
