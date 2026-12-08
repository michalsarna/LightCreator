🌐 **English** · [Polski](Narzedzia-projektowe) · [简体中文](Design-Tools-ZH) · [한국어](Design-Tools-KO)

# Design Tools

![Node editing](https://raw.githubusercontent.com/michalsarna/LightCreator/main/docs/screenshots/07-nodes.png)

## Drawing
* Rectangle, ellipse, line, polyline and text tools; select, move and resize with handles.
* **Automatic shapes:** triangle (Y), five-pointed star (S), regular polygon (G, 3 to 360 sides chosen in a popup), heart (K) and spiral (I). Drag a box (Shift keeps it square); the result is an ordinary editable Bézier shape. A small window in the corner of the work area sets the number of sides or of turns (3 by default); it has no OK button and stays while the tool is active; the polygon has a slider from 5 to 36 sides and the spiral one from 1 to 24 turns next to the number box (3 to 360 and 1 to 30), and a change also reshapes the shape drawn last.
  ![Shapes](https://raw.githubusercontent.com/michalsarna/LightCreator/main/docs/screenshots/16-shapes.png)
* **Tool bar groups:** selecting / node editing, then insert tools, then the shape operations (union, intersection, subtract, exclusive or), then navigation, separated by lines. A double arrow at the edge of a bar means more icons are out of sight: scroll to reach them.

## Node editing (N)
Drag nodes and handles, switch corner / smooth, insert (double-click a segment) and delete nodes, turn segments into lines or curves, open and close paths. Open it from the second tool, **Arrange → Edit nodes** (N), the right-click menu, or by double-clicking a shape. Clipart is editable the same way. Text is not converted automatically: use **Arrange → Convert to curves** first.

## Text (T)
Live text from system fonts (family search, bold, italic, size, letter and line spacing, alignment), convertible to curves. Devanagari and Arabic are not shaped.
![Text](https://raw.githubusercontent.com/michalsarna/LightCreator/main/docs/screenshots/08-text.png)

## Shape operations
* **Boolean:** union, intersection, subtract, exclusive or.
* **Offset:** grow or shrink outlines, keeping or replacing the original.
* **Round corners:** **Arrange → Round corners…** rounds sharp straight corners with a given radius; with two straight lines selected it joins them with an arc. In the node tool the bar rounds only the selected corners.
  ![Round corners](https://raw.githubusercontent.com/michalsarna/LightCreator/main/docs/screenshots/23-rounded-shapes.png)
* Numeric position and size, rotate, flip, align, centre on bed, **centre on each other** (the centres of the selected objects, groups counting as one, go to one point), grid array, copy / paste / duplicate.
* **Arrange bar:** a narrow strip of icons between the work area and the side panel with align, centre, turn, mirror, group, lock and order commands for the selection (hover for names). The **Arrange** menu holds the same commands and more (see [Menus](Menus#arrange)), with the operations on shapes together and **Adjust image…** / **Trace image…** at the end.
* **Group** (Ctrl+G) and **lock** (Ctrl+L). Locked objects cannot be moved, edited or deleted but can be selected and copied (the copy is unlocked).

## Selection
The square handles around a selection resize it. **Click a handle** (without dragging) and they become round corner handles that rotate the selection about its middle (Shift snaps to 15°) and diamond edge handles that slant it along that edge; click a handle again to go back to resizing. A click on the line of the selected object does the same as a click on a handle.

**Snap to objects** (the target icon next to the magnet in the bar over the work area, and **View → Snap to objects**; saved with the settings): while you move a selection, its left, middle and right line (top, middle, bottom) jump to the same line of a nearby visible object when it comes within about 8 screen pixels, and a magenta guide line shows where it joined. It works independently of **Snap to grid**; objects on hidden layers are not snap targets.

Drag left → right: only objects wholly inside. Right → left: everything touched. Shift+click or Ctrl+click adds to the selection (or takes out what is in it). A corner handle keeps the proportions; with Shift it resizes freely. Escape twice returns to the select tool. The right-click menu holds the common commands.

## View and navigation
* **Tabs and panes:** every open drawing, the preview, the G-code of a project as text, the analysis of a G-code file and the camera view (when it is shown as a tab in the work area) are **tabs**. **View → Split view: side by side** or **Split view: one above the other** divides the work area into up to three panes (a second pane is made when the first one holds two tabs or more; the menu also changes the direction of the panes there are), and **View → Single view** puts all the tabs back together. Every pane has its own bar of tabs and no list to choose from; the **+** at the end of the bar (**New tab**) makes a new drawing. **Drag a tab** to another pane (or inside its bar to another place), or use its menu (right click): **Move to pane N** (the other panes, and a new one when there is room), **Open in a separate window** (the preview, the G-code text and the camera; the window remembers its place, and **Back to the main window** or closing the window puts the tab back) and **Close tab**. The last tab of a pane closed closes the pane, and the others close up. Nothing is opened twice: opening a project that is open already shows its tab, and there is one preview, one camera view and one G-code text for a project. A drawing in another pane is shown for looking, with a zoom of its own; a click on it makes it the active one (the one the tools, the menus and the keys work on). The layout is remembered. Step by step: [Panes and Tabs](Panes-and-Tabs).
* **Variable names:** **Settings → View options… → Show variable names** (off by default) shows the name of the variable in italics and brackets, for example *(machine_name)*, beside the label of every field that has one for the own G-code; a click on it copies `{machine_name}` to the clipboard, ready to be pasted into a box of own G-code.
* **Layer names:** **Settings → View options… → Show layer names** (off by default) writes the name of a layer that has shapes beside its colour in the row of layers under the work area (long names are cut, the whole one is in the tip; the row scrolls sideways when it is full).
* **Preview G-code:** the button next to **Save G-code** on the bar over the work area makes the program of the project, with the postprocessors that are switched on, and shows it **as text in a tab** (**Preview G-code: name.gcode**, the name of the project file or `job`); nothing is written to the disk. The text is coloured (G and M words, axes, speeds and tools, line numbers; comments dim) and open to edits; above it are the number of lines and, after an edit, **Changed by hand**.
  * **Save G-code** in the tab writes the text as it is to a file.
  * **Make again** makes it from the project again. With edits the first click turns the button into **Lose the edits?** and the second one throws them away.
  * **Analyse** shows the toolpaths of the text in the analysis of G-code (another tab).
  * **Line numbers and stages:** the numbers of the lines stand on the left (only shown, never in the file), and every shape has its name (**Shape 1**, **Shape 2**…) beside its first line. The list of **Stages** on the right has a small box for the start, side A and B, every layer, element and shape, every stop (M0) and the end of the job: a click brings its line to the top of the text. The stage of the first line in view is lit.
  * **Folding, the preview of one shape, colours and font:** an arrow by the number of a line that starts a block (a side, an element, a layer, a pass, a shape, a pass of a shape) folds the block to that line, with how many lines it hides beside it; a click there opens it again. The right button on a stage of the list folds or unfolds it, and **Preview** opens a window with only that shape on the material of the whole job, as if nothing else were made, with its length of cut and time. The editor has the colours of the colour scheme; its typeface (Noto Sans Mono, JetBrains Mono, IBM Plex Mono, Fira Mono) and size are set in **Settings → Program options → G-code editor**, the same in every program.
  * **Save and Cancel:** in **Settings → Program options** the typeface and size are taken when the window is saved or closed; **Cancel** at the bottom of the window puts back the options as they were when it opened.
  * **Objects beside the work area:** a job is made only of what lies at least partly on its work area. When the preview opens, the G-code is shown or the machine starts, a note at the bottom of the window says how many objects lie wholly beside the work area (or beside the work areas of the sides or faces) and are not in the job, and how many reach beyond its edge (they are in the job, but the machine may not reach all of them); × closes it.
  * While it has no edits the text follows the project: it is made again by itself a moment after you save the project, change its notes (the **Description** tab), change the device (its G-code settings, for example) or switch postprocessors. Changes of the drawing alone do not make it again (press **Make again**). Edits are never thrown away on their own.
  * A tab with edits is marked with a dot, and closing it asks whether to save them. The G-code text of a project is closed with the project.
  * **Preview G-code** does not run the check before the job (the **Save G-code** button of the bar does), and a job started with **START** is sent as the program makes it, without the edits or the postprocessors.
* **Notes in the G-code:** the notes of the project (the **Description** tab, saved in the project file) are written at the top of every G-code file as comments, after the line `; LightCreator job — <device>`: one `; Note: …` line for each line of the notes. Brackets become `<` `>` and `;` `%` become commas so that the comment cannot end early; empty lines are left out, long lines are cut into pieces of 100 characters, and at most 60 lines are written.
* **Preview G-code after saving:** **Settings → View options… → Preview G-code after saving** (off by default) opens the saved file in the analysis of G-code after every **Save G-code**.

**Numbers of the work area:** the rulers, the grid (and snapping to it), the pointer position in the status bar and **X** and **Y** in Properties count from the zero of the machine, as the G-code does. With the zero at the front left, 0 is at the bottom left of the work area and Y grows up; with the zero at another corner the numbers count from that corner, as the machine does. **X** and **Y** of a selection are its corner nearest to the zero (the bottom left when Y grows up).

Pan (H), zoom in (Z), zoom out (X), **Fit work area** (Ctrl+Shift+0), **Fit all objects** (Ctrl+Shift+9). Hold **Space** to pan with any tool. The work area auto-fits the window until you zoom by hand. **Settings → View options…**: main and secondary grid (show, distance between lines, colour), the background colour of the work area and the colour of the space around it, line thickness, and the switches above; **Reset grid** goes back to the defaults.
![Grid](https://raw.githubusercontent.com/michalsarna/LightCreator/main/docs/screenshots/15-grid-layers.png)

## Importing
* **SVG:** curves stay Béziers; colours map to layers.
* **Bitmaps:** PNG, JPEG, BMP, GIF, WebP, with rotate, flip, brightness, contrast, gamma, auto levels, negative.
  ![Image import](https://raw.githubusercontent.com/michalsarna/LightCreator/main/docs/screenshots/13-image-import.png)
* **Illustrator / PDF / EPS / VectorCraft:** first page, vector paths, from a PDF-compatible Illustrator file or one of the old PostScript kind.
* **SVG:** the pictures in an SVG come with its paths, on the active layer.
* **DXF (`.dxf`):** **File → Import → Import DXF…** (also **Open…** and drag and drop) reads an ASCII DXF (R12 and newer): lines, polylines with bulges, arcs, circles, ellipses, splines and blocks (with their scale and rotation) as outlines, in millimetres (the unit of the file is read), arcs and circles as curves. Lines that meet (within 0.01 mm) become one path. The layers of the DXF go to the layers of the program one after the other (the first on layer 1, and so on; the rest on the last). What is not a line (text, hatches, dimensions) is left out and named in the status bar. **Arrange → Auto-join paths…** / **Close path with tolerance…** join and close paths by a tolerance of your own, and **File → Export → Export selection as SVG…** / **Export selection as DXF…** write the selected shapes.
* **LightBurn and MillMage projects (`.lbrn2`, `.lbrn`, `.mage`):** **File → Import → Import LightBurn / MillMage project…** (or drag and drop) reads rectangles, ellipses, polygons, stars, paths with curves, groups, text (as outlines, so it looks the same without the font) and bitmaps with their rotation and mirroring. The layers come with their kind (line, fill, offset fill, image), speed, power, passes and interval, and the drawing is turned over to this program's Y axis using the height of the selected device's work area. The shapes are added to the open drawing (one undo takes them back); the layers of the file are used for layers that have no shapes yet. Things LightBurn has that are not read yet (for example tool layers T1/T2, variable text, QR codes) are left out and named in the message. A MillMage project (`.mage`) has the same shapes; its layers come as *Line* layers with the default settings. Tested against projects saved by LightBurn 2.1.04 and 2.2 and MillMage 0.9.
* **Files of other programs, both ways:** DXF (the current kind and R12, *legacy*), Illustrator (also the old PostScript kind), SVG with its pictures, and LightBurn (`.lbrn2`, `.lbrn`) and MillMage (`.mage`) projects are read, and written back the same. **File → Export** writes them back: **Export DXF…** (the current kind), **Export DXF R12 (legacy)…**, **Export Adobe Illustrator…**, **Export LightBurn project…** (`.lbrn2`, or `.lbrn` when you name the file so) and **Export MillMage project…**, besides **Export SVG…**. Curves are kept (DXF flattens them to 0.01 mm); pictures go into SVG, LightBurn and MillMage files and are left out of DXF and Illustrator files (the program says how many).
* **UGS Designer files (`.ugsd`):** **File → Import → Import UGS design…** (or drag and drop) reads paths with curves, rectangles (also with rounded corners), ellipses, points, text, pictures and groups; hidden objects are drawn too. Every way of cutting becomes a layer: pockets and fills as *Fill*, the rest as *Line*. UGS is a milling program, so its feeds and depths are not taken for the laser. V-carving, surfacing, height maps, tabs and start depths are not supported and are named in the message.
* **Trace image:** **Arrange → Trace image…** (with a picture selected) turns dark or light areas into Béziers with threshold, speckle filter, simplification and smoothing.
* **Edit image…** (**Arrange** menu, the menu of the right mouse button, or the orange button of the **Picture styles** tab) opens the photo editor of the selected picture: a **brush**, an **eraser** (it paints white), a **clone stamp** (Ctrl+click, Cmd+click on a Mac, where to copy from, then paint) and a **fill** of the area of similar greys around a click, in greys only, with size, hardness, opacity and tolerance, Undo and Redo. The wheel zooms, the right or the middle button moves the picture; the drawing changes only on **Apply**.
* **Convert to image…** (shapes selected, no picture among them) turns them into one picture: preview, resolution (DPI), size, filled closed shapes and line width. **Delete the objects afterwards** removes the shapes; **Hide the objects** leaves their outlines out of the preview only.
* **Hide the picture** in the windows **Trace image** and **Style trace** shows the result alone in the preview.
  ![Trace](https://raw.githubusercontent.com/michalsarna/LightCreator/main/docs/screenshots/14-trace.png)
* **Style trace:** **Arrange → Style trace…** draws a picture again as lines in one of 21 styles (squiggles, a spiral, stippling, hatching, flow lines, one continuous line…): see [Style Trace](Style-Trace).
  ![Style trace](https://raw.githubusercontent.com/michalsarna/LightCreator/main/docs/screenshots/14b-style-trace.png)

## Saving and export
Native `.cre` projects (images, notes and the overlay picture embedded) with **File → Save** / **Save as…**; **File → Export**: G-code, SVG, HPGL (`.plt`) / DXF for Ruida and Trocen, and the selection as SVG or DXF. See [Menus](Menus#file).

## Arranging, copying and generating

The **Insert** menu has the tools of the left palette that insert objects (**Rectangle (R)**, **Ellipse (E)**, **Triangle (Y)**, **Star (S)**, **Polygon (G)**, **Heart (K)**, **Spiral (I)**, **Line (L)**, **Polyline / pen (P)** and **Text (T)**; the tool in use is ticked), then **Generate shape…** (the generators of plugins) and **Online clipart…**.

The commands of the **Arrange** menu below are the same in LightCreator, MillCreator and PenCreator:

* **Auto-join paths…** joins open paths whose ends are nearer than a tolerance; **Close path with tolerance…** closes the ones whose two ends are that near. **Dogbone / T-bone corners…** adds a notch to every sharp corner so that a round bit reaches it (milling). (**File → Export → Export selection as SVG…** / **Export selection as DXF…** write the selected shapes, all when nothing is selected.)
* **Grid array…** puts copies of the selection in rows and columns. **Circular array…** puts copies round the middle of the selection over a **Total angle** (360° goes all the way round), turned with their place or only moved. At most 2000 copies are made.
* **Copy along path…**: select the shapes, then the path **last**; copies are put every **Distance** along it and may be turned with it. **Text on path…**: select the text, then the path last; the outlines of the text are bent along the path from **Start** (afterwards they are outlines, not text).
* **Trim by shape…**: select the lines, then a closed shape **last**; the parts inside (or outside) are kept, cut where the lines cross its outline. **Remove duplicates** deletes shapes with the same outline on the same layer (the selection, or the whole drawing). **Break apart** makes one shape of every outline. **Simplify…** takes away the points within a **Tolerance** of the line.
* **Serial text…**: select a text; it is copied in a grid with its `{n}` counted up, or, with **Read a CSV file…**, once for every row, `{1}`, `{2}`… being the columns. **Barcode / QR code…** puts a QR code or a Code 39 barcode on the active layer as outlines (make them large enough for the job).
* **Nest shapes…** packs the selected shapes on an area of *Area width* × *Area height* from the corner of the page, with a *Distance* between them. With **By the real outlines** (on by default) it packs them by their true shapes: a small part goes into the hole of a big one, an L into the corner of another, a group stays one part, and **Turning** lets a part turn by half, quarter or eighth turns. **What does not fit goes on new sheets** puts the rest on new sheets: every sheet is a new tab with the same layers and material (save it and run it after this one); without it what does not fit stays where it was. Switched off, the shapes are packed by their boxes in rows (*Allow turning* lays a tall one down). **Measure…** shows the size, position, area and length of the selection and, for two shapes, the distances between them.

In the **Trace image** dialog the picture can be zoomed with the scroll wheel or the **Zoom in**, **Zoom out** and **Reset view** buttons, dragged, and seen whole again with a double click; **Trace the light areas** traces the light parts instead of the dark ones, and the green **Trace** button makes the outlines. (A picture under the drawing, from a file or the camera, is the camera overlay: **View → Overlay from…**, see [Devices and Controllers](Devices-and-Controllers#camera).)

## Ruler, selection and the node bar

* **Ruler (M):** the tool after **Zoom out (X)** in the palette. Drag from one point to another, or click two points: a line over the drawing shows the length, ΔX, ΔY and the angle, in the units of the program. A point near a node of a shape takes the node itself (otherwise the grid when snapping is on). A click on a straight segment of a shape (a side of a rectangle, a line) measures that segment. The measurement stays until the next one, **Esc** or another tool; nothing in the drawing is changed.
* **Right click with a tool** (a shape, the pen, the node tool, the ruler…) works as a double **Esc**: back to **Select (V)** with nothing selected; a line being drawn with the pen is finished first. With the select tool the right click opens the context menu as before.
* **Several objects selected:** besides the frame of the whole selection, every object has a thin dashed frame of its own.
* **The node bar** shows the keys after the names: **Corner (C)**, **To line (L)**, **To curve (S)**, **Add node (I)**, **Delete node (D)**, **Round (R)**, **Break (B)**. **Open / close** is gone: **Break (B)** opens a path, and a path is closed by dropping one of its ends onto the other.
* **A layer that is not made** (its output switched off) shows its objects faded towards the work area.

## Preview: buttons and dimensions

* The options of the bar of the preview are **buttons**: light blue while they are on (as the button of the camera view), a click turns them on or off.
* **Dimensions** shows the sizes of the job as on a technical drawing: the width and height of the whole, of every part (when there are a few), and how far the whole is from the zero of the machine when the zero is in the picture.

* **Pictures:** TIFF (`.tif`, `.tiff`) is read too, as PNG, JPEG, BMP, GIF and WebP.

## Dimensions on the work area, the ruler and the node menu

* **Dimensions** (the button next to **Toolpaths** on the bar over the work area) shows the drawing as on a technical drawing: the width and height of the whole and of every outline (the outside and the holes of a shape each by itself), and the diameters of the round ones, the same ones named once (**4 × Ø 6**). It changes nothing in the drawing.
* **Ruler (M)** takes a node of a shape (a square marks it), the middle of a segment (a diamond) or the centre of a circle or an ellipse (a circle). A click on a circle shows its radius from the centre to the point clicked and its diameter; on an ellipse both radii and the radius to the point; on a curve its length, and when the curve is an arc of a circle, the radius drawn from the centre to the point clicked and its length.
* **Node edit:** a right click on a node or a segment opens the menu of the node bar; **Smooth** has the key **G**, and the radius of **Round (R)** stands after its button.

## Units

* **Settings → Program options… → Units** chooses the units the program shows lengths in: millimetres, centimetres, metres, inches or feet, or **As the device**. They are used by the sizes in **Properties**, the ruler, the **Dimensions** over the drawing and in the preview, and the technical drawing.
* **The units of the device** (millimetres or inches, in the device window) are those of the machine: the G-code is written in them. A device in inches gets **G20** and every length and feed in inches; a device in millimetres **G21** and millimetres. Make sure they are the units the controller works in.
* When the device counts in the other system than the program (inches against millimetres), the dimensions and the ruler show both: the units of the program first, those of the machine in brackets, for example **25.4 mm [1.000"]**.
