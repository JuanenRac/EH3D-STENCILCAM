# EH3D-STENCILCAM: not yet

Good ideas that are not in the current version. Writing them here keeps anybody from implementing them early or twice.

| Idea | Why not yet | Revisit when |
|---|---|---|
| Openings that follow a polygon or a track at an angle in the window, in the drawing and in the check of the ratios | `polygon_openings` writes them to G-code and HP-GL, but the window says it leaves them out, the drawing holds only circles and rectangles and `check` cannot judge their ratios | the reader of drawings takes polylines and the ratios use the area and the perimeter |
| Obround openings in the drawing that is written | The drawing holds circles and rectangles, the same entities the reader of drawings takes; an obround opening is refused, or left out with `--force` | the reader of drawings takes slots or polylines with arcs |
| Openings that follow any joined outline | A joined pad is opened only when it is a rectangle, a rounded rectangle, an obround or a circle along the axes; another outline (an L, a chamfered pad, a rounded pad at an angle) is a note | the paths can follow a general outline and its offsets are checked |
| The drawing in the older version 12 of the format | The light polyline that the reader takes belongs to version 13 and later, so the drawing is written as version 14 | the reader takes the older polyline of version 12 |
| Cutting a steel sheet in several passes | One pass at constant power is the only cut written | a person cuts steel with a laser and says what it needs |
| The ratios drawn on the openings of the picture | The window lists the smallest ratios and those of the weakest openings as text; the picture marks only the openings that will not release the paste | the window has been looked at on a screen and finished |
| A real paste layer and a real laser | Only the example layers and a twin of the laser link have been used | a person cuts a stencil and prints paste with it |
| Arcs in the cut paths | Round and obround openings are written as short lines, which keeps the file simple and the check exact | a controller needs fewer lines |
