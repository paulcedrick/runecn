# How close it is to shadcn

Compared at 2x: shadcn's CSS in Chromium 153 and runecn in Rune, both
without a GPU. Rerun with `reference/compare.sh button`. In each image shadcn is on top, runecn below
it, and the difference, three times brighter, at the bottom.

[Light](images/button-light.png) · [Dark](images/button-dark.png)

`reference/button.html` is written by hand from shadcn's source at the pinned commit, with the
Tailwind classes worked out to plain CSS. It is not the output of the shadcn CLI, and it has not been
checked against the live docs page.

## Button

Matches, in light and dark, for all six variants and four sizes:

- Every box edge, focus ring and underline lands on the same device pixel. One glyph edge, in the
  "Outline" and "Link" labels, is a pixel off.
- Sampled fills and ring colours are equal or 1 apart out of 255, at rest, hovered, pressed, focused
  and disabled.
- Hover fades and the press shift use shadcn's 150 ms timing. Tests check that real hover and focus
  paint the same as the states shown side by side in the gallery.

### Differences we could not close

| Difference | Why |
| --- | --- |
| Glyph and rounded corner edges are anti-aliased slightly differently | Different rasterizers. The largest difference on any one pixel is about 100 out of 255; it is hard to see without zooming in. |
| On Linux, a browser's button can be a point narrower or wider | Chromium rounds each letter's width there when font hinting is on; Rune never does. The comparison turns hinting off, and then widths agree. |
| The focus ring appears at once; shadcn fades it in over 150 ms | Rune's `focus_ring` has no transition. |
| The link underline is a second copy of the label, swapped in on hover | Rune has no hover style for text decoration. It looks the same. |

### Left out for now

- `aria-invalid` and `aria-expanded` looks: they come with Field and the menus.
- The corner and border changes inside a Button Group.
- `render`, shadcn's way to turn a button into a link. Rune's `headless::Button` is always a button.
- Right-to-left layout hasn't been tested.

## Built on `rune-headless`, not `rune-kit`

Each component paints itself and takes behaviour from `rune-headless`. Button was the test.

This is `rune-kit`'s own Button on our theme, with ours under it:

![rune-kit's Button above, runecn's below](images/rune-kit-button.png)

`rune-kit` gets the size, corners, font and outline variant right from the theme alone. It can't get
the rest, because its variants are its own:

| shadcn | `rune-kit`'s Button |
| --- | --- |
| Flat default fill | The contrast variant has a gradient |
| Secondary is a grey fill | No such variant; the nearest is an outline |
| Destructive is a red tint, with a red ring | Red text on an outline, with the grey ring |
| Hover swaps the fill for another, often translucent one | Hover lays a colour over the fill |
| Focus also colours the border | Ring only |
| Press moves the button down a point | No movement |
| Link variant | None (there is a separate `Link`) |

Restyling it would mean painting over it, variant by variant. `rune-headless` takes any element and
adds the role, name, Enter and Space, focus, and disabled handling. That is the split shadcn has with
Base UI, and `rune-kit`'s Button is built on the same thing. It also suits copying source into an
app: `button.rs` is one file that depends on the theme and on Rune.

The cost is more code per component: about 360 lines for Button. It will be highest for the
overlays, where the kit does a lot of layout. Dialog is the next one to test this on.

`theme::kit` still fills in Rune's `Kit`, so an app can use a `rune-kit` component we haven't
rebuilt and have it look at home. Only Button has been looked at that way.
