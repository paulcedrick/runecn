# How close it is to shadcn

Compared at 2x: shadcn's CSS in Chromium 153 and runecn in Rune, both
without a GPU. Rerun with `reference/compare.sh <component>`. In each image it writes, shadcn is
on top, runecn below it, and the difference, three times brighter, at the bottom. Here is Button's:
[light](images/button-light.png), [dark](images/button-dark.png).

The pages in `reference/` are written by hand from shadcn's source at the pinned commit, with the
Tailwind classes worked out to plain CSS. They are not the output of the shadcn CLI, and have not been
checked against the live docs pages.

## Button and the simple components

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

- `aria-invalid` and `aria-expanded` looks. No form control here needs the first, since each has its own
  `invalid`; the second comes with the menus.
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

## Textarea

Every box edge and ring lands on the same device pixel in each state, and so does the height it grows to.
Flat areas are at most 1 apart out of 255, and no pixel more than 93, on glyph edges. It has Input's
differences too: the focus look appears at once, the caret and selection are Rune's, and the text stays 14
points.

| Difference | Why |
| --- | --- |
| No handle in the corner to drag it taller | Browsers add it. Rune has none. |

It grows with its text, as `field-sizing-content` makes shadcn's. `.max_h(..)` after `build` stops it and
scrolls. `.on_submit(..)` isn't there: Return adds a line.

## Checkbox

Every box edge, ring and check lands on the same device pixel. Flat areas are at most 1 apart out of
255, and no pixel more than 66, on curves and glyphs.

| Difference | Why |
| --- | --- |
| The box changes colour on a spring of about 150 ms | shadcn uses a 150 ms curve. Rune's `El::motion` for fills and borders takes only a spring. |
| The focus border and ring appear at once | As on Button. |

`indeterminate` draws what shadcn's draws: the same check, on an unfilled box. Screen readers hear "mixed".

## Switch

Every box edge and ring lands on the same device pixel, in both sizes. Flat areas are at most 1 apart out
of 255, and no pixel more than 60, on curves. The thumb slides with shadcn's 150 ms curve; the track's
colour changes on a spring of the same length, as on Checkbox, and the focus look appears at once.

## Radio Group

Every circle, dot and ring lands on the same device pixel. Flat areas are at most 1 apart out of 255, and
no pixel more than 89, on glyph edges. Nothing moves or fades, which is how shadcn's is.

The arrow keys choose the next item as they reach it, skip disabled ones, and go round from the last to
the first, as Base UI's do.

## Toggle

Every box edge and ring lands on the same device pixel, for both variants and all three sizes. Flat
areas are at most 1 apart out of 255, and no pixel more than 102, on glyph edges. Hover fades with
shadcn's 150 ms curve. A change of `pressed` takes a spring of the same length, as on Checkbox, and the
focus look appears at once.

## Toggle Group

Every box edge, shared line and ring lands on the same device pixel: spaced and joined, across and down,
in three sizes. Flat areas are at most 1 apart out of 255, and no pixel more than 91, on glyph edges.

One Tab stop, then the arrow keys along the group's direction, round the ends and past disabled items.
Tab comes back to the item you left. All as Base UI does it.

| Difference | Why |
| --- | --- |
| In a joined group, the focused item's ring is painted above everything in the window | shadcn lifts the item over its neighbours with `z-10`. Rune has no order that depends on focus, only `El::raise`, which goes to the top. It shows only if something covers part of a focused group. |
| `variant` and `size` are set on the group, not per item | shadcn's items take them too, for a group that sets none. |

## Slider

Every thumb, track and ring lands on the same device pixel: one, two and three thumbs, across and
upright, at both ends. Flat areas are at most 1 apart out of 255, and no pixel more than 60, on the
thumbs' curves.

`rune-headless` has `Slider` and `RangeSlider`, but neither stands upright or has a third thumb, and a
`RangeSlider` leaves a press on its track to you. So the behaviour is in `slider.rs`, after Base UI's: a
press on the track brings the nearest thumb, a thumb pushes the next one along, each thumb is a Tab stop
of its own, Shift with an arrow or Page Up and Down goes ten at a time, and Home and End stop at the
neighbouring thumb.

| Difference | Why |
| --- | --- |
| It needs a key of its own | A drag has to know how long the track is, and Rune finds that by key. |
| `Slider::new` always takes a list of values, and so do its handlers | shadcn takes a number or a list, and draws two thumbs for a number by itself. |

Left out: `minStepsBetweenValues`, `thumbCollisionBehavior` (always `push`, the default),
`thumbAlignment` (always `edge`, as shadcn sets it), and laying it out from right to left.

## Progress

Every track and bar lands on the same device pixel. Flat areas are at most 1 apart out of 255, and no
pixel more than 84, on glyph edges. A new value slides in over 150 ms with Tailwind's curve.

| Difference | Why |
| --- | --- |
| `ProgressLabel` and `ProgressValue` are `.title(..)` and `.show_value(true)` | They share the value and the name with the bar, which shadcn passes down through React's context. `.label(..)` names it without drawing anything. |
| A long label and value don't wrap onto two lines | They sit in one row above the track. shadcn wraps all three. |

Left out: `ProgressTrack` and `ProgressIndicator` on their own, for a bar you restyle: edit the copied
file. With no value (`None`) the track is empty, as it is in shadcn, which has no looping animation.

## Button Group

Every corner and shared line, and the focus rings over them, land on the same device pixel, across and
down, with buttons, text, an Input and a Select in the group. The exception is one line between two
buttons, a pixel off where the widths of the text before it add up to half a pixel. Flat areas are at
most 1 apart out of 255. Text in an item after the first can start a fraction of a pixel off, which
changes glyph edges by up to 146.

Button, Input and Select take `.joined(..)`, which squares the corners and drops the border they share
with their neighbour. In shadcn the group's CSS reaches into its children to do that. Here each item is
a function that gets its place in the group, so a control of your own can join too.

| Difference | Why |
| --- | --- |
| A focused button's or select's ring is painted above everything in the window | As in Toggle Group: Rune can't order siblings by focus. An Input is above its neighbours all the time instead, which looks the same unless two of them touch. |
| An Input in a group with no width of its own is very narrow | A browser's input asks for room for about 20 letters, and Rune's for none. Give the group a width. |

Left out: `render` on `ButtonGroupText`. To make the text a label for the field beside it, use a `Label`
there instead.

## Input Group

Every border, ring, button, icon and line of text lands on the same device pixel: an Input or a
Textarea, with addons before, after, above and below it, and in a Button Group. Flat areas are at most 1
apart out of 255. Text after an addon can start a fraction of a pixel off, which changes glyph edges by
up to 146.

| Difference | Why |
| --- | --- |
| A press on an addon goes to a Textarea too | shadcn looks for an `input` only, so beside a Textarea a press does nothing there. |
| In a Button Group, its ring is painted over both neighbours | shadcn lifts the focused item with `z-10`, but only if it is the item itself that has focus. Here that is the input inside, and the next item covers one side of the ring. |
| The border and ring change at once | As in Input. |
| Screen readers don't hear a group around it | shadcn sets `role="group"` with no name, which says nothing. |

`InputGroupInput` and `InputGroupTextarea` are an ordinary `Input` and `Textarea` handed to
`InputGroup::input(..)` and `InputGroup::textarea(..)`. `InputGroupText` is `.text(..)` on an addon.
`.tight()` on an addon is the `pl-0.5!` shadcn's `https://` example puts on the input. As in shadcn, a
disabled button fades the whole group.

## Field

Every label, line of help, error, border and ring lands on the same device pixel: above and beside a
control, invalid, disabled, as a card in each state, and in sets and groups. Flat areas are at most 1
apart out of 255, and no pixel more than 110, on glyph edges, except for the first row below.

| Difference | Why |
| --- | --- |
| Text typed into an invalid field keeps its colour | shadcn makes the whole field red, and an Input inherits it. Rune's colours don't reach children, and the border, label and error are red already. |
| Screen readers read the help and the error with the control | shadcn leaves that to you, through `aria-describedby`. |
| The label only names the control if you give it `.labelled_by("<key>-label")` | shadcn needs `htmlFor` and `id` for the same. A Field can't reach into a control it is handed. |
| `orientation="responsive"` is `.horizontal(wide)`, where you work out `wide` | Rune has no container queries. shadcn switches from 448 pixels. |
| Beside its label, an Input needs a width | shadcn gives the Input all of it and the label what is left, down to its longest word. |
| Help beside a control isn't balanced over its lines | Rune has no `text-wrap: balance`. |

`FieldLabel`, `FieldTitle`, `FieldDescription`, `FieldError` and `FieldLegend` are methods on `Field`,
`FieldContent` and `FieldSet`, and a FieldLabel around a Field is `.card(checked)`. In a card, keyboard
focus shows two rings, the card's and the control's, as shadcn's CSS works out: the rule meant to hide
the inner one loses to the control's own.

Left out:

- Links inside a description, and anything but text inside a label. `.child(..)` takes what you build.

## Dialog

The comparison has the dialog open over the gallery's page. Every box edge lands on the same device
pixel, and inside the panel flat areas are at most 1 apart out of 255. The blurred page behind is at
most 4 apart where it is flat. Opening and closing use shadcn's 100 ms and CSS's `ease`; a test checks
that both are under way at 50 ms and over just after 100.

| Difference | Why |
| --- | --- |
| The blur behind is very slightly different around text | Two approximations of the same 4 point blur. |
| The footer's buttons are always in a row | shadcn stacks them in windows under 640 points. Set your own layout with one `.child(..)` if yours gets that narrow. |
| A text field takes focus on opening before an earlier button does | Rune's modals look for a field first, Base UI for the first control of any kind. `.autofocus()` on the one you want overrides it. |

Left out:

- Underlined links inside the description, as in Alert and Empty.
- Opening and closing itself. shadcn's Dialog can hold its own open state; here the app always does.
  See below.
- `DialogClose` as a part of its own: any Button whose handler closes the dialog does the same.

## Select

Every box edge lands on the same device pixel, for the trigger in each state and for two open lists, a
short one and one that has to scroll. Flat areas are at most 1 apart out of 255, and no pixel more than
73, on glyph edges.

Where the list goes was worked out from Base UI's source and from tests here. It has not been compared
with the live library in a browser.

| Difference | Why |
| --- | --- |
| A list cut off by the window keeps its height as it scrolls | Base UI's grows until it fills the window. |
| Resizing the window refits the open list | Base UI closes it. |
| The arrow keys skip disabled items | Base UI stops on them, but won't choose them. Rune's lists skip them. |
| A label too long for the list ends in "…" | shadcn cuts it off mid-letter. |
| The focus border and ring appear at once | As on Input and Button. |

Left out:

- Typing on the closed trigger to change the value. Open the list first.
- Icons and other content inside an item: an item is its label.
- Choosing several items.
- `SelectContent`'s `side` and `align`. `.align_item_with_trigger(false)` is there; the list then goes
  below the trigger, or above it where there is no room.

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

The cost is more code per component: about 336 lines for Button.

### Does it hold up for overlays?

Yes. Dialog was the test, and it needed less of our own code than Button did.

| | Comes from |
| --- | --- |
| Role, name and description for screen readers | `rune-headless` |
| Closing on Escape and on a press outside | `rune-headless`, through Rune's `El::modal` |
| Keeping Tab inside, and the page behind out of reach | Rune's `El::modal` |
| Focus on opening, and back to the trigger on closing | Rune's `El::modal` |
| Playing the exit after the app has dropped the dialog | Rune |
| The panel, header, footer, close buttons, backdrop, sizes and timing | `dialog.rs` |

`dialog.rs` is 281 lines, about a quarter of them comments and blanks. None of it handles focus or keys,
except one call, `.preserve_focus_on_press(true)`, that keeps focus where it is when you press an empty
part of the panel. `rune-kit`'s Dialog is about 1,200 lines with its documentation; it can also be dragged and
resized.

What an app writes for one dialog:

1. A `bool` in its state.
2. `.on_press(..)` on the trigger, to set it.
3. `.open(..)` and `.on_close(..)` on the Dialog, to read and clear it.
4. Once per window, not per dialog: `let mut layer = Vec::new()`, and
   `rune_headless::root(page, layer)` around the page.

shadcn needs none of these four for a simple dialog, because React components hold state and portal
themselves. `rune-kit` asks for the same four: they come from Rune's model, where a view is a function of
the app's state, not from building on `rune-headless`.

Select holds up too, though it is longer, at 659 lines. Opening, moving through the list, finding an
item by typing, closing, and handing focus back all come from `rune-headless` and Rune. What we wrote
beyond paint is what neither has: laying the chosen item over the trigger, and the two scroll buttons.

Five things to know when writing the next overlay:

- Put the transition on the outermost element you hand over. Rune plays an exit only there, and an
  ancestor's default fade hides a child's own.
- `Transition::none()` shows only that element at once, and what is in it still fades in. Add
  `.mount_whole()`.
- Don't paint from `TextEdit::focused`, or any other focus held in the app's state. Rune moves focus
  when an overlay opens without rebuilding the view, so it is a step behind. Use the `focus_*` styles.
- Focus rings follow the browser's rules without help: after a press, a dialog that opens on a field
  shows the field's ring, and one that opens on a button shows none until a key is used.
- `memo::window_layout(key)` says where the trigger is while the view is being built. It is `None` the
  first time, and Rune builds the view again once it knows.

`theme::kit` still fills in Rune's `Kit`, so an app can use a `rune-kit` component we haven't
rebuilt and have it look at home. Only Button has been looked at that way.
