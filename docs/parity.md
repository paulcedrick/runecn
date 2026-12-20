# How close it is to shadcn

Compared at 2x: shadcn's CSS in Chromium 153 and runecn in Rune, both
without a GPU. Rerun with `reference/compare.sh <component>`. In each image it writes, shadcn is
on top, runecn below it, and the difference, three times brighter, at the bottom. Here is Button's:
[light](images/button-light.png), [dark](images/button-dark.png).

The pages in `reference/` are written by hand from shadcn's source at the pinned commit, with the
Tailwind classes worked out to plain CSS. They are not the output of the shadcn CLI, and have not been
checked against the live docs pages.

## All twelve components

Measured over every pixel of each page, light and dark, except the gallery's sidebar and its "Live"
button, which the reference pages leave out:

- Every flat area is within 2 out of 255 of shadcn's, usually equal.
- What is left is on edges: glyphs, icons, rounded corners and scaled pictures, where the two
  rasterizers blend differently. No pixel is more than 112 out of 255 apart.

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

## The simple components

| Component | Difference | Why |
| --- | --- | --- |
| Avatar | In light mode the hairline over a picture is multiplied into it; shadcn keeps the darker of the two | Rune's `Darken` paints the clear middle of the border black. |
| Alert | A long description can break its lines elsewhere | shadcn uses `text-wrap: pretty`. Rune has it for a whole app (`rune::text::set_pretty_wrap`), not for one text. |
| Empty | Lines are balanced by searching for the narrowest width that fits | Rune has no `text-wrap: balance`. The lines break in the same place on the gallery's page. |
| Empty | The dashes are a fixed 3 points on, 3 off | Chromium stretches them a little to fit each side. |
| Skeleton | Stands still under reduced motion; shadcn's keeps pulsing | Rune's loops stop then, and it is kinder. Spinner keeps turning, as shadcn's does. |

The comparisons show Skeleton and Spinner at the start of their loop. Their timing is Tailwind's, read
from its source, not compared frame by frame.

Left out for now:

- `render`, which turns a Badge into a link or a button, and `aria-invalid` on it.
- Pressing a Label to focus its control. It comes with Field.
- A Spinner inside a Button or a Badge, and a Kbd inside a Tooltip.
- Underlined links inside Alert and Empty text.
- A border under a Card's header, which shadcn pads for when you add one.

## Input

Every box edge and ring lands on the same device pixel, at rest, focused, disabled and invalid. Flat
areas are at most 1 apart out of 255, and no pixel more than 64, on glyph edges.

| Difference | Why |
| --- | --- |
| The focus border and ring appear at once; shadcn fades them in over 150 ms | Rune's `focus_within_ring`, which draws both, has no transition. |
| The caret and the selected text's background are Rune's | shadcn leaves them to the browser, and each browser differs. |
| The text stays 14 points in a narrow window | shadcn uses 16 below 768 pixels, to stop phones zooming in on the field. |

A press on the field shows the focus look, as browsers do for text fields; on Button only the keyboard
does.

Left out:

- `type="file"` and its styles: a native app opens a file dialog from a Button.
- Other `type`s. `.secure(true)` is `type="password"`; the rest only change what browsers check, or
  which keyboard a phone shows.
- Pressing a Label to focus its Input. It comes with Field. `.labelled_by(..)` already gives the Input
  its Label's name.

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

The cost is more code per component: about 336 lines for Button. It will be highest for the
overlays, where the kit does a lot of layout. Dialog is the next one to test this on.

`theme::kit` still fills in Rune's `Kit`, so an app can use a `rune-kit` component we haven't
rebuilt and have it look at home. Only Button has been looked at that way.
