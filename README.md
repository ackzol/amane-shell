# Amane overlay geometry fix

Replace the existing `src/overlay/` directory with this `src/overlay/` directory.

Fixes:
- `Region::left()` and `top()` now return the origin (`x`, `y`).
- Adds `right()` and `bottom()` as origin plus size.
- Adds `Region::new`, centre/contains/validation helpers.
- `place_popover` positions below the anchor, flips above when appropriate,
  and clamps to the screen bounds.
- Includes unit tests for region edges, screen clamping, and flipping.

Important position note:
The geometry helper needs the actual button rectangle (`anchor`) and the
monitor rectangle (`screen`) in the same coordinate space. The Amane cheat
sheet documents LayerWindow anchors and margins, but does not document a
widget-bounds API or absolute x/y setter for LayerWindow. Therefore this
folder computes the correct position once you supply the button bounds; it
cannot automatically discover the clicked button's real screen position by
itself. Your current Quick Settings LayerWindow still uses fixed top/right
margins until the app can provide the anchor bounds or a supported positioning
mechanism.
