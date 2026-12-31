# Virtual microphones

[HLJOMR](../../README.md) · [日本語](README.ja.md) · [Placement examples](PLACEMENTS.md)

A microphone above a snare drum hears the stick hit the head. A microphone underneath picks up more of the wires rattling against the lower head. This module lets you explore how position, distance and direction change the two signals.

The [Web Audio module](microphones.js) takes a mono sound source. The [snare example](snare.js) places one microphone 12 cm above the drum and another 16 cm below it. Load the two scripts in that order. In the example, `ac` is an AudioContext and `source` is a mono AudioNode.

```js
const rack = Microphones.createRack(ac, source, ac.destination);
const pair = snarePair(Microphones);
rack.apply(pair);
rack.apply([{ ...pair[1], pan: 0 }]); // Listen to the lower mic in the center.
rack.dispose();
```

This is a study of direct sound. It uses approximate pickup patterns, delay and tone changes. The models have not been calibrated against specific commercial microphones. The standalone instrument examples do not automatically include this module.

[Configuration details in Japanese](README.ja.md) · [Rights review](RIGHTS.md)
