# Tessera visual design

## Brief
The subject is fitting pieces into a square until no more will go. It's played by one person,
at a desktop with a mouse or on a phone held upright. The design's main job is to keep the board,
the piece in hand and where it would land readable at a glance. Everything else stays secondary.

The visual world comes from the subject's own vocabulary: **a mosaic studio**. The 8×8 board is a
setting bed of dark grout on the studio wall. The pieces are clusters of glazed ceramic tesserae,
waiting in trays marked out on the plaster. A full row or column sets, and lifts off as a
finished strip.

## Tokens

| Name | Hex | Role |
| --- | --- | --- |
| Lime plaster | `#CBC7BB` | Background: the studio wall, warm grey |
| Plaster shade | `#BCB7A9` | The pause button's face |
| Setting bed | `#3A3F44` | The board |
| Socket | `#444A50` | An empty cell, a shade lighter than the bed |
| Ink | `#2B2E31` | Text on plaster |
| Chalk | `#EEEBE2` | Guide marks, the landing preview, text on the bed |

The glazes, one per family of shapes:

| Glaze | Hex |
| --- | --- |
| Terracotta | `#C87A5E` |
| Sage | `#93AD8C` |
| Teal | `#67A3A0` |
| Ochre | `#CFA855` |
| Lavender | `#A795C0` |
| Slate blue | `#869CC0` |
| Rose | `#CD9492` |

Each glaze is at least 3:1 against the bed, the WCAG floor for non-text contrast. Ink on plaster
and chalk on the bed are both over 7:1. A unit test in `src/theme.rs` checks all of these, for
every theme.
The border round the bed alternates two quiet earth tones, umber `#A98F76` and lichen `#8E938A`.

These are the **Studio** theme, where games start until another is unlocked and chosen. As the
score passes a milestone the studio washes into the next theme over about a second, and the
theme's name rises over the bed. A theme reached in a finished game is unlocked:

| Theme | From | Character |
| --- | --- | --- |
| Studio | 0 | Lime plaster, grey grout, muted earth glazes |
| Garden | 5,000 | Sandstone, olive grout, clay pot and leaf glazes |
| Terrazzo | 10,000 | Cream wall, warm charcoal grout, pastel chip glazes |
| Azulejo | 15,000 | White wall, cobalt grout and frame, bright sea glazes |
| Seaglass | 25,000 | Pale sea wall, deep teal grout, frosted glass glazes |
| Byzantine | 35,000 | Gilded wall, oxblood grout, gold and lapis frame, jewel glazes |
| Night Kiln | 75,000 | Dark wall and bed, light ink, ember glazes |
| Aurora | 150,000 | Night-blue wall and bed, light ink, glowing glazes |

Every theme keeps each glaze in its family's place (the first is always the reddest, the fourth
always the ochre the primary button uses), so the pieces stay recognisable. Text on a glazed tile,
the primary button's label and the title's letters, has its own colour, dark in every theme;
Night Kiln's ink is light, for its dark wall. Shadows are the same in all of them. With reduced
motion the change is instant.

**Gilded tiles** are the same gold in every theme, `#F2C446`, brighter and warmer than any
glaze, with a four-pointed white glint, so they read as treasure rather than as another
family. The gallery hangs each finished panel in the theme it ended in, so it fills with
the studio's whole range.

**Type:** Alegreya Sans, a humanist sans with calligraphic roots. It has the slightly
hand-cut feel of lettering set into a mosaic. Its old-style figures sit well beside the tiles.
Bold is for numbers, the name and callouts, and Regular is for labels and help. Sizes follow
12 / 18 / 24 / 36 steps relative to the cell size. Labels are in sentence case.

**Tiles:** each tessera is drawn in code:
- a glaze-coloured face;
- a lighter upper-left bevel and a darker lower-right one;
- a pale sheen near the top-left corner.

Each tile's corners are nudged by a fixed hash of its position, and its glaze varies by a few
percent. No two tiles are quite alike, as with hand-cut tiles, and they never change from
frame to frame.

## Layout

**Wide** (a desktop window): three columns. On the left, the name, score, best, combo and a
little help, with the pause button at the foot. The bed is in the middle. On the right, the
three tray slots stack next to the mouse hand.

```
 Tessera     ▪▫▪▫▪▫▪▫▪▫▪▫▪▫▪▫▪▫▪      ⌜     ⌝
             ▫ ▣▣ ·· ·· ·· ▣▣ ▫         ▣▣▣
 Score       ▪ ▣▣ ·· ▣▣ ·· ·· ▪      ⌞     ⌟
 1 240       ▫ ·· ·· ▣▣ ▣▣ ·· ▫      ⌜  ▣  ⌝
 Best 4 810  ▪ ·· ·· ·· ·· ·· ▪        ▣▣▣
             ▫▪▫▪▫▪▫▪▫▪▫▪▫▪▫▪▫▪▫      ⌞     ⌟
 [ ‖ ]
```

**Tall** (a phone held upright, or a tall window): a score bar on top, with the best under the
score, the combo beside it and the pause button at its right end. The bed fills the width, and
the tray's three slots sit in a row under it, where a thumb reaches.

## Principles
- **The one bold element is the tiles.** The bed is dark and still, and the plaster is quiet.
  Colour belongs to the glazes alone.
- **Structure carries information.**
  - Empty sockets carry the mosaicist's faint chalk guide ticks at their corners.
  - Tray slots are marked by the same ticks on the plaster, rather than drawn as boxes.
  - While you carry a piece, its landing spot is outlined in chalk. Any row or column it
    would complete lights up, so you see the clear before you make it.
  - A tray piece that fits nowhere is washed out to grey.
- **The piece in hand is lifted.** It grows from tray size to board size and casts a soft
  shadow. On a phone it's drawn above the fingertip, so the finger never hides it.
- **Motion answers actions** (see `fx.rs`). There is no ambient motion. Reduced motion turns
  every movement into an instant change.
- **Plain copy.** "No room left", "Combo ×3", "Drag pieces onto the bed".

## Rejected
- **Rounded card panels for the score and tray.** The tray first had filled plaster wells, which
  read as a UI kit. Guide ticks say "put it here" in the studio's own language.
- **Bright, saturated "candy" blocks on a dark background.** That look belongs to other
  block games and fights the brief's soft, muted palette.
- **Middle-dot key hints** ("Esc · pause"). The help is short plain lines instead.
