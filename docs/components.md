# Component checklist

In build order: each one uses things made before it. The list follows shadcn's docs at the pinned
commit. The two Rune columns name what the source at the pinned commit provides; **headless** is
behaviour with no looks, which is what we build on, and **kit** is Rune's own styled version, useful
to read.

"Looks only" means there is no behaviour to provide. "None" means there is some, and we write it or
take it from the kit's source.

## Done

| Component | `rune-headless` | `rune-kit` |
| --- | --- | --- |
| [x] Button | `Button` | `Button`, `IconButton` |
| [x] Badge | looks only | `Badge` |
| [x] Separator | looks only | `Divider` |
| [x] Label | looks only | inside `Field` |
| [x] Kbd | looks only | `Keybind` |
| [x] Card | looks only | `Card` |
| [x] Alert | looks only | `Callout` |
| [x] Skeleton | looks only | `Skeleton` |
| [x] Spinner | looks only | `Spinner` |
| [x] Avatar | none | none (an image with a fallback) |
| [x] Aspect Ratio | looks only | `AspectRatio` is a media viewer type, not a component |
| [x] Empty | looks only | none |
| [x] Input | `TextField` | `TextInput` |
| [x] Dialog | `Dialog` | `Dialog` |
| [x] Select | `Select` | `Select` |
| [x] Textarea | `TextField` with `.multiline(true)` | `TextArea` |

## 1. Form controls

| Component | `rune-headless` | `rune-kit` |
| --- | --- | --- |
| [ ] Field | `FieldGroup` | `Field` |
| [ ] Checkbox | `Checkbox` | `Checkbox` |
| [ ] Switch | `Switch` | `Switch` |
| [ ] Radio Group | `RadioGroup`, `RadioItem` | `RadioGroup` |
| [ ] Toggle | `Toggle` | `Button` with `.pressed(..)` |
| [ ] Toggle Group | `Segmented`, with `.as_toggle()` to pick several | `SegmentedControl` |
| [ ] Slider | `Slider`, `RangeSlider` | `Slider`, `RangeSlider` |
| [ ] Progress | none | `Progress`, with its accessibility role |
| [ ] Button Group | looks only | none |
| [ ] Input Group | looks only | none |

## 2. Showing and hiding in place

| Component | `rune-headless` | `rune-kit` |
| --- | --- | --- |
| [ ] Tabs | `Tabs` | `SegmentedControl` with `.as_tabs()` |
| [ ] Collapsible | `Disclosure` | `Collapsible` |
| [ ] Accordion | `Disclosure` per item | `Accordion` |
| [ ] Scroll Area | scroll bar behaviour in `scroll_bar` | `ScrollBarStyle` |

## 3. Overlays

Dialog came first: it settled the backdrop, layering, and enter and exit motion for the rest.
[What it taught us](parity.md#does-it-hold-up-for-overlays).

| Component | `rune-headless` | `rune-kit` |
| --- | --- | --- |
| [ ] Alert Dialog | `AlertDialog` | none |
| [ ] Sheet | `Dialog`; `DrawerState` adds swiping, left and right only | `Drawer` |
| [ ] Drawer | `SheetState` (bottom, with drag and detents), `DrawerState` (left, right) | `Sheet`, `Drawer` |
| [ ] Popover | `Popover` | `Popover` |
| [ ] Tooltip | `Tooltip` | `Tooltip` |
| [ ] Hover Card | `HoverCard` | `HoverCard` |
| [ ] Dropdown Menu | `Menu` | `Menu` |
| [ ] Context Menu | `Menu` | `context_menu` |
| [ ] Combobox | `Combobox` | `Combobox` |
| [ ] Command | `Combobox` covers filtering and keys | `PopupList` |
| [ ] Toast | `Toast`, `ToastRegion` | `Toast`, `ToastRegion` |

Rune and shadcn use "sheet" and "drawer" the other way round.

## 4. Larger pieces

| Component | `rune-headless` | `rune-kit` |
| --- | --- | --- |
| [ ] Breadcrumb | none | none |
| [ ] Pagination | none | none |
| [ ] Table | `Table` | `Table` |
| [ ] Calendar, Date Picker | `MonthGrid`, `DatePicker` | `DatePicker` |
| [ ] Menubar | `Menu` with `.as_menubar()` | `Menubar` |
| [ ] Resizable | `SplitScope` | `SplitView`, `SplitPane` |
| [ ] Sidebar | none | `Sidebar` |

## Not planned yet

Navigation Menu, Carousel, Input OTP, Native Select and Direction are mostly about the web. Chart is
a project of its own (`rune-kit` has `LineChart` and `BarChart`). Item, Marker, Message, Message
Scroller, Bubble, Attachment, Questionnaire, Code Block and Trace are newer pieces aimed at chat
apps. Data Table and Typography are guides, not components.

## Later, outside this list

`rune-cli` runs any `rune-<name>` program on `PATH` as `rune <name>`, so the copy CLI could be a
`rune-cn` binary used as `rune cn add button`.
