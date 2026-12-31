# How the instruments make sound

[HLJOMR](../../README.md) · [Instrument catalog](../../instruments/) · [Equations and methods in Japanese](README.ja.md)

Imagine plucking a string closer to the bridge. The note can stay the same while the tone gets brighter. To explore changes like this, we separate three questions. What starts the vibration? What keeps vibrating? How does the sound reach a listener?

This guide describes techniques in the research plans. The [working single-note models](../../shared/voices/) use a subset of them. Each instrument page separates the current prototype from experiments still to come.

## Comparing two sounds

Keep the note and playing strength fixed. Change one thing, such as where the string is plucked. Compare the first instant, the steady sound and the fading tail separately. A change that makes the attack more natural can also make the tail too short.

The [test reports](../disclosure/) include measured output and the conditions used to produce it. A microphone recording, a listening test and a numerical check answer different questions.

## Modes

A drumhead can move as a whole or split into patches that move in opposite directions. Each pattern has its own frequency and rate of decay. We call these patterns modes. A strike excites several of them at once. [Equations](README.ja.md#modes)

## Contact

A soft hammer stays in contact with a surface longer than a hard one. The force grows as the surfaces compress and stops when they separate. This helps explain why the start of a note changes with playing strength. [Equations](README.ja.md#contact)

## Pluck

Waves travel in both directions from the point where a finger releases a string. That position determines which overtones start out strong. The bridge transfers some of the vibration to the body. [Equations](README.ja.md#pluck)

## Bow

Bow hair grips the string, pulls it along, then slips. The repeating motion feeds energy into the string. Moving the bow changes how soon waves return from the bridge. [Equations](README.ja.md#bow)

## Pickup

An electric guitar pickup senses changes in a magnetic field. Two pickups at different positions can produce different tones from the same vibrating string. [Equations](README.ja.md#pickup)

## Bore

Inside a wind instrument, pressure waves reflect at openings and changes in tube width. Opening a finger hole gives air another path and changes the resonances. [Equations](README.ja.md#bore)

## Jet

In a flute, a thin stream of air flows across an edge. The time it takes to reach that edge matters. Changing the speed or angle can shift the sound into another register. [Equations](README.ja.md#jet)

## Reed

A clarinet uses one flexible reed. An oboe uses two facing each other. As the gap changes, more or less air enters the instrument. [Equations](README.ja.md#reed)

<a id="lip"></a>

## Lip vibration

For brass instruments, the player’s lips form a moving opening. The mouthpiece and bell shape how strongly different overtones emerge. [Equations](README.ja.md#lip)

<a id="free"></a>

## Free reeds

A free reed can swing through its slot, as in a harmonica. Several reeds can draw air from the same chamber. [Equations](README.ja.md#free)

<a id="wind"></a>

## Wind supply

An air chamber stores pressure. On an organ, opening another valve can change the air supply to a pipe that is already sounding. [Equations](README.ja.md#wind)

## Membrane

A stretched drumhead moves air inside the drum. That air can set the opposite head vibrating. Tension and the position of the strike affect which patterns are loudest. [Equations](README.ja.md#membrane)

## Plate

A cymbal bends and stretches under a strike. A strong hit can move energy between patterns of vibration, so the high frequencies can grow after the stick has left the metal. [Equations](README.ja.md#plate)
