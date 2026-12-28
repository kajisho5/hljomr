"""Create reproducible inputs for ultra-optimization 0.5.1 under a scratch folder."""
import random,sys
from pathlib import Path
work,baseline,candidate=map(lambda a:Path(a).resolve(),sys.argv[1:4])
work.mkdir(exist_ok=True)
rng=random.Random(int(sys.argv[4]))
rates=[44100,48000,88200,96000,176400,192000]
def row(k,i,n=24):
    return f'{rates[i%6]},{[801,900][i%2]},{k},{rng.randint(1,127)},{n},{i%3}'
inputs={'empty':'','one':'48000,900,81,115,450,0','bad':'48000,0',
        'edges':'\n'.join(row(k,i) for i,k in enumerate([21,34,35,44,45,59,60,76,77,85,86,94,95,108])),
        'equal':'48000,900,81,38,24,1\n'*10,
        'mixed':'\n'.join(row(rng.randint(21,108),i) for i in range(16))}
with (work/'race.toml').open('w') as f:
    print('rounds = 5',file=f)
    for mode in ['serial','batch','broken']:
        path=baseline if mode=='serial' else candidate
        print(f'[[entry]]\nname = "{mode}"\ncmd = ["node", "{Path(__file__).with_name("setup.cjs").resolve()}", "{path}", "{mode}", "{{in}}"]',file=f)
        if mode=='broken': print('broken = true',file=f)
    for k,data in inputs.items():
        (work/k).write_text(data)
        timed='true' if k in ['equal','mixed'] else 'false'
        print(f'[[case]]\nname = "{k}"\nin = "{k}"\ntime = {timed}',file=f)
