# Gradient backgrounds

The [32 original cases](../../crates/engine/tests/gradients.rs)
sample a two-pixel box at one quarter and three quarters along its
axis. Each case counts once, only if both RGBA8 samples match exactly.
Red to blue gives (191, 0, 64) then (64, 0, 191) at full opacity.
Reversing the axis reverses the pair. Unsupported declarations leave
the prior green fill. Invalid computed shorthands reset both values
and expose the white canvas. Invalid computed image longhands leave
the base color in place.

The [additional checks](../../crates/engine/tests/gradients/controls.rs)
cover cloned geometry, color inheritance, clipped destinations, invalid
geometry and the 1,023 to 1,025 byte boundary. The scaled replay uses
a 16-row surface and compares rows 5 through 12 with an eight-row
window and 2.5 CSS px of scroll at scale two.

In the [guest comparison](../../crates/isolator/tests/gradients.rs),
a linked rule supplies a horizontal red-to-blue image on blue. The
element turns it into a vertical ramp. The attribute uses transparent
to red over blue. For four rows or columns expect red channels
223, 159, 96, 32 and blue channels 32, 96, 159, 223. The attribute
reverses the channel sequences. Require the same destination throughout
the 4 by 4 box and none elsewhere. Recheck at offsets 0, 1, 3 and 4
under each policy. A clipped inline block shows the original six-pixel
ramp through a black border. None of these replays inflates the matrix.
