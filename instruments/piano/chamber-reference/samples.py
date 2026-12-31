from measure import ThreadPoolExecutor, decimate, keys, np, q, write


def sample(spec):
    k, v, label = spec
    x, _ = q.render(k, v, 96000, 1.2, label)
    y = decimate(x, 2)
    y[-3840:] *= np.cos(np.linspace(0, np.pi / 2, 3840))[:, None] ** 2
    return np.pad(y, ((0, 2400), (0, 0)))


with ThreadPoolExecutor(4) as ex:
    for v in [38, 76, 115]:
        x = np.vstack(list(ex.map(sample, [(k, v, "full") for k in keys])))
        print(v, "peak", np.max(abs(x)) * 30)
        write(f"Keys-v{v}.wav", x * 30.0)
    variants = [
        "initial",
        "dense",
        "full",
        "locked",
        "vertical",
        "light",
        "slow",
        "softer",
    ]
    y = np.vstack(list(ex.map(sample, [(68, 76, mode) for mode in variants])))
    print("ablation peak", np.max(abs(y)) * 30.0)
    write("Gsharp4-models.wav", y * 30.0)
