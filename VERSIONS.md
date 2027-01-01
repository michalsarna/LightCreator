# Versions

Each release gets the next version number and a branch with the same name. Newest first.

## v1.6.2 (not released yet)

* **Shift draws a level or an upright line** with **Line (L)** and, for each part, with **Polyline / pen (P)** (baseCreator v4.1.1): level when the pointer has gone further to the left or the right, upright when it has gone further up or down. Without Shift nothing changes.
* **A shape is taken hold of by its line** (baseCreator v4.1.2): inside it the pointer is the ordinary one and a drag draws the selection rectangle, so what lies in a big frame can be selected without moving the frame. Pictures and letters are still dragged from anywhere on them, and a click inside a shape selects it as before. A selection rectangle drawn to the left takes what it touches, no longer the frame it is drawn in.
* **One element at a time** makes a drawing that was grouped as a whole part by part (baseCreator v4.1.3): a group inside a group is an element of its own, and so is a shape that lies in the big group only. Before, the outermost group was one element, so the option changed nothing in such a drawing. What lies inside another part is made before it, the frame round the parts last, and shapes that make a hole in one another stay together.

## v1.6.1

* **One copy of the program at a time** (baseCreator v4.1.0): started again while it runs, also by opening a project from the file browser, the program opens the project in the window that is already there and brings it to the front. Two copies used to write over each other's settings and recovery files. The other programs still run side by side with it.
* **Refresh** of the preview (shown when the project has changed since) is a big green button at the top right, over the navigation cube. The picture stays where it is when the button comes and goes.
* Newer libraries: i_overlay, flate2, ureq.

## v1.6.0

* **The times of a running job in the status bar** (the same clock as in MillCreator and PenCreator; baseCreator v4.0.7): beside the progress bar there is how long the job has run and about how long it still takes. The time left counts the waits and the speeding up of the machine, follows the pace it really keeps (a changed speed override too), and stands still during a pause.
* **Live laser Position** has the mark of the other programs: a red dot with the laser on, a blue ring with it off, orange when the controller does not tell.
* **The program starts on Windows without OpenGL 2** (baseCreator v4.0.8): on a virtual machine, a remote desktop or a computer with only the basic display driver it used to end at once without a word. The window is then drawn with DirectX 12, which comes with Windows. When neither works, a message says so.

## v1.5.9

* **Objects beside the work area are seen on a dark background** (baseCreator v4.0.6): a black line on a nearly black space around the work area was hardly seen. There, a colour that does not stand out is drawn lighter; on the work area the objects keep the colours of their layers, and an object across the edge has each part in the colour for its background. The colours of the layers do not change.

## v1.5.8

* baseCreator v4.0.5, the same as in the other programs: nothing changes in LightCreator itself (the list of layers of the other programs is easier to read).

## v1.5.7

* **The connection over USB is not lost any more when a line takes a moment to go out** (Windows; baseCreator v4.0.4): a line had only 5 ms to be handed to the port, and when the driver needed longer the program took it for a lost connection, connected again and the job was gone. Now a line has up to 3 seconds. When a connection really is lost, the console says why.

## v1.5.6

* **The colours of the preview can be changed**: click the colour in the list *Operations* of the preview and choose another one, for the operation or, with *Colour by → Layer*, for the whole layer. The arrow beside it brings the automatic colour back. Only the picture changes, not the layer, the project or the G-code, and the choice is remembered.
* **Mirror image in the product preview** (baseCreator v4.0.2; the plugin of T-shirts and hoodies): the objects are shown turned over left to right, as a drawing cut mirrored for a heat press comes out on the garment. It is on in a new preview and can be switched off in the left column. In a project whose preview was arranged before, it is off, so the arrangement stays as it was.
* **Bags, mugs and bottles in the product preview**: version 1.1.0 of the plugin, now called *T-shirts, bags, mugs and bottles* (**Settings → Plugins…** offers the update), has tote, drawstring and paper bags, four mugs, and thermal, sports, wine and beer bottles, in true size; mugs and bottles also with the surface round them unrolled. The sizes of small products are written with the millimetres (baseCreator v4.0.3).

## v1.5.5

* **Snap to grid takes the secondary grid too** (baseCreator v4.0.1): when it is switched on, objects, nodes and drawn points jump to the nearest line of either grid, not only of the main one. It works at every zoom, also where the secondary grid is not drawn (200 % and less).

## v1.5.4

* **The title bar of every window is in the colour of the scheme** (baseCreator v4.0.0): *Round corners*, *Program options*, *Online clipart* and all the others, also the questions about saving and closing, which now have a cross and can be moved, and the window of a project of another program (it was yellow). The title and the cross are black or white, whichever reads better on the colour. The red window of a machine alarm stays red.

## v1.5.3

* **Rounded corners that can be changed later** (baseCreator v3.9.8): a shape remembers its sharp corners, so the radius can be set again as often as one likes, also after the shape was moved, scaled or saved, and 0 brings back what was there (a rectangle, a text). Drag the **round handle inside a corner** of a selected shape (Shift: steps of 1 mm, double click: sharp corners), use the slider **Round corners in Properties** (for several shapes, groups and texts too) or *Shape operations → Round corners…*.
* **Corners between curves are rounded too**: letters, traced pictures, hearts, shapes bent into an arc. The rounding and the arc can each be changed or taken away without the other.
* **Fixed: Online clipart stopped after the first search** (baseCreator v3.9.9), with every picture waiting for ever, because the picture service refuses too many requests. The pictures now come many at a time and only once; when the service still wants a pause, the window says so and goes on by itself, and what could not be loaded has a button **Try again**. The pictures also no longer stand in a slanting line while they load.
* **Fixed: a shape that looks closed was not filled** (baseCreator v3.9.9), such as the ring of the "power" clipart: many pictures leave out the sign that closes a line. Objects already in your projects are filled too.
* **A clipart of several parts is placed as a group** (baseCreator v3.9.9): every line is an object of its own, and a hole stays a hole.

## v1.5.2

* Updated libraries (baseCreator v3.9.7): the one that joins, cuts and offsets shapes (i_overlay 9.4.0), the macOS menu bar (muda 0.22.3) and the Windows system calls (windows-sys 0.101). Nothing changes in how the program is used.

## v1.5.1

* **Bold and italic in every font** (baseCreator v3.9.5): a font without a bold or an italic face of its own (Arial Black, a font of one face) gets its letters made thicker or slanted by 12°, as in other programs; before, *Bold* and *Italic* changed nothing in it. A bold letter takes as much more room as it got thicker, and a notch narrower than the extra thickness closes, as in a real bold. A text with *Bold* or *Italic* ticked in such a font looks different now and is a little wider.
* **A selection in the photo editor** (baseCreator v3.9.6): in *Edit image…* the new tool **Select area** marks a part of the picture with a drag, and the brush, the eraser, the clone stamp and the fill then work only inside it. **Cut out** (Ctrl+X) puts the part into the clipboard and leaves white in its place, **Copy** (Ctrl+C) only puts it there, **Delete** makes it white, **Escape** drops the selection. **Paste as a new picture** (Ctrl+V) puts the picture of the clipboard on the page as a picture of its own: a part copied in the editor lands exactly where it lay. **Crop to selection** keeps only the selected part; with **Apply** the picture on the page becomes that part, in the same place.
* **Fixed**: while the photo editor was open, Delete and the arrows acted on the drawing, so Delete could take away the picture being edited (baseCreator v3.9.6).

## v1.5.0

* **Newer window library** (baseCreator v3.9.4): egui and eframe 0.38.1, with faster text where font sizes are mixed and fixes for screenshots, and the ZIP library 9.10.0 with small fixes for reading archives.

## v1.4.9

* **Asked before a job when objects lie beside the work area** (baseCreator v3.8.9): START (also from a pendant or gamepad, and Start from line…) does not start at once any more when some objects lie beside the work area. A window says how many and asks: **Continue** (green) starts the job, **Cancel** (blue) goes back to the project. With *Do not show again in this session* ticked, **Continue** also starts the next jobs of this project without asking, until it is opened again.
* **The note about those objects can be kept away**: the note shown with the preview and the G-code has *Do not show again in this session* too. Ticked, it does not come back for this project until the project is opened again.
* **An arc left or right too** (baseCreator v3.9.0): beside the round handle under the selection there is one at its right side, which bends the selection left or right. Both arcs are there together, each with its own angle (↕ and ↔ in *Properties*, two rows in *Bend into an arc…*), and changing one leaves the other as it is. The handles turn with a turned text.
* **A short text or a column of letters bent into an arc** is not squeezed to nothing or blown up any more, and can be bent much further (baseCreator v3.9.0).
* **A text cut into pieces** (baseCreator v3.8.9): a right click on a text offers *Split into lines*, *Split into words* and *Split into letters*. Each piece becomes a text of its own in the same place, with the same font, layer and group; spaces and line ends are left out, and the letters of a bent text follow its arc.
* **Nest into the area** is also in *Arrange* in the menu of the right button (baseCreator v3.8.9).
* **Trace image draws a smooth line** (baseCreator v3.9.1): the outline runs where the greys at an edge say it is, between the pixels, so slanted and round edges have no steps any more, with sharp corners left sharp. **Smoothing** takes out what ripples are left (0 turns it off), and **Auto** puts the threshold halfway between the background and the shapes. The preview of a big picture is that of the result now.
* **Trace image makes a group** (baseCreator v3.9.2): every closed line is an object of its own, and *Ungroup* sets them free. A hole stays a hole in the print, in *Convert to image*, in the product preview and in the offset.
* **The settings of the jog buttons are off while a job runs** (baseCreator v3.9.3), like the buttons themselves: the step, *Hold to move*, *Keyboard* and the speed.

## v1.4.8

* **A closed tab comes back to its place** (baseCreator v3.8.8): the camera view, the preview, the G-code and the product preview open again in the pane (or the window) they were closed in, also when that pane went away with them, and the pane has its size again. Before, they opened in the pane used last. The program remembers this after it is closed too; *View → Single view* forgets it.

## v1.4.7

* **The program is no longer closed by the system after hours with the camera on** (baseCreator v3.8.7): with the screen off, or the window minimised or covered, the pictures of the camera piled up in the memory (tens of gigabytes after an hour) until the system ended the program, also in the middle of a job. Now only the newest picture waits. All earlier versions have this fault.
* **The work goes on with the screen off**: photos, the time-lapse and videos, stops for a photo, connecting again, the web page with its STOP and the automatic saving did not go on while the window was not drawn. A program that is asked to close then, with unsaved work, stays and asks.
* **Text is typed on the work area**: a click with the text tool puts a blinking cursor there, without the word *Text* to type over, and the letters appear where it stands. When the last letter is taken away, the cursor waits for new ones; a text left without letters goes when another tool is chosen. A click between the letters moves the cursor, a drag selects them, a double click with the select tool opens a text again. The *Properties* tab still has the font and all the rest, also before the first letter. (baseCreator v3.8.6)
* **Dragging, turning and sizing are smooth**: objects with many curves, whole groups and big projects follow the pointer three to four times faster, and the view moves and zooms faster too. The automatic saving and the web server no longer break into a drag. A great many small objects selected at once have thin plain frames instead of dashed ones.
* **Anything can be bent into an arc, and smoothly**: a selected text, shape, picture or group has a round handle under it. Drag it up for an arch or down for a smile; the work area shows the result and the angle while you drag (*Shift*: steps of 15°, *Esc*: back, double click: straight). *Properties* has an *Arc* slider for everything, not only for a text. The project keeps what the objects were before: their arc can be changed later, also after moving, turning or saving, and 0° brings the original objects back. Pictures can be bent too, also in the window *Bend into an arc…*. (baseCreator v3.8.5)
* **Curves look round**: a long gentle curve was drawn on the work area as a polygon. What is exported or sent to the machine was right.

## v1.4.6

* **The selection frame no longer sticks to the pointer** (baseCreator v3.8.2): when the mouse button was let go outside the window, the program took it for still pressed, and the frame, an object or a slider followed the pointer with nothing pressed (Windows and macOS).
* **The computer stays awake while a job is sent**: it does not go to sleep by itself until the machine has done the job, also while the job waits at a pause. The screen may still go dark, and closing the lid of a laptop still puts it to sleep.
* **Saving to the file of the project goes on in the background**, also the automatic saving: the window does not wait for it, and you are told only when it fails. The project counts as saved when the file is written; closing a tab or the program waits for that.
* **The Groups tab comes forward by itself** when a group is selected or made; when it is deselected, the tab that was shown before comes back.
* **Nesting turns the shapes by any angle** when more of them fit so: in a nesting area and in *Nest shapes…*, where *Turning* has the new choice *Any angle* (on by default). Quarter turns are kept when everything fits with them.
* **Zoom up to 100,000 %** (it was 10,000 %): a millimetre is 2,000 pixels wide. Curves are drawn finer the closer you look, so a circle stays round.
* **Resume is dimmed while a job runs**: it is live only when the job is paused or held (and with a controller that does not tell its state).
* **The password of a camera stays in the program** (baseCreator v3.8.4): the web server no longer gives out the address of a camera that has a user name and a password in it; its page shows the picture of the program instead, while the camera view is open. The zip of diagnostics now hides passwords given as `?user=…&password=…` too, not only those before the `@`.

## v1.4.5

* **Groups in groups** (baseCreator v3.8.0): grouping groups keeps them inside the new group, up to 30 one in another, and *Ungroup* takes apart only the group made last: *group 1* and *group 2* put into *group 3* are *group 1* and *group 2* again.
* **Groups tab** in the right panel while a grouped object is selected: the tree of its groups. A click on a group or an object selects only that one on the work area, to move, turn, size and change it inside its group; Ctrl or Shift adds to the selection; a double click or the pencil names a group. An older version opens such a file with the outermost groups only, and loses the tree and the names when it saves.
* **Bend into an arc…** (*Arrange* menu, right bar, right-click menu): bends the selection into an arch or a smile by an angle or a radius, shown on the work area before *Apply*. A text selected alone stays a text, with its *Arc* in Properties next to the font; other shapes and groups are bent together as one piece and become curves. An older version shows a bent text straight.
* **Node edit, key I**: with the pointer on the line the new node comes under the pointer, also when nothing is selected. Beside the line it goes in the middle of the segment, as before.
* **Groups keep their shape when they are aligned**: *Align* and *Centre on each other* move a whole group as one object, also together with other groups and objects; until now *Align* moved every shape inside it. A single group is aligned to the work area. A group with a locked object stays where it is. The grid and circular arrays and *Copy along path…* copy a group as a group.
* **Ctrl+U** (⌘U on a Mac) ungroups too, as Ctrl+Shift+G does.
* **The preview is made only when its tab is opened, gone to or clicked**, not while the project is being changed, also with the preview in a pane beside the drawing. When the project has changed since, a line above the picture says so, with a *Refresh* button; TEST and the switch of the side in the preview make it again too. The *Toolpaths* over the work area follow the drawing as before.
* **The buttons *Preview…* and *Camera view*** bring an open view to the front first when it is behind another tab, in a pane that is not in use or in a window of its own; they close it when it is in front.
* **Outline and Outline frame** go only round the objects that lie on the work area; what lies wholly beside it is ignored, as in the job. It no longer stops them, nor *Save G-code*, with the message that the frame is outside the usable area. An object on the work area that reaches beyond it (or into a margin) still stops the frame: the warning has a bar in the colour of the theme and a blue *Cancel* across its bottom.

## v1.4.4

* The dependencies are up to date (usvg and resvg 0.51, i_overlay 9.3, getrandom, roxmltree; baseCreator v3.7.9).

## v1.4.3

* **Nesting areas** (baseCreator v3.7.6–v3.7.8): a right click on a rectangle offers *Make nesting area*. The rectangle becomes a place to nest shapes in: drawn dashed in green with a pale fill and its name, it is never burned, framed, exported or printed. *Nest into the area* at the bottom of the right bar (also in *Arrange* and in the right-click menu under *Arrays and nesting*) puts as many of the selected shapes into it as fit, by their real outlines, around what already lies in the area, at the gap and in the turns of *Nest shapes…*; what does not fit stays where it was, selected. The areas are numbered in the order they were made; with several, a window asks which one to fill (the area under the mouse stands out), unless one is selected together with the shapes. The area may be turned; it stays a rectangle (curve, node, boolean and offset commands leave it alone), and a click inside it picks what lies there. The same right click turns it back into a rectangle. An older LightCreator does not know areas and makes such a rectangle as a plain one.
* The dependencies are up to date (serde 1.0.230; baseCreator v3.7.5).

## v1.4.2

* **USB connection to GRBL waits for the board to start** (baseCreator v3.7.4): opening a USB port restarts an Arduino, so the program sends nothing (no soft reset, no status request, no line) until GRBL prints its banner; a board that did not restart gets the soft reset after 3 s, as before. Bytes sent during the bootloader of an Arduino Mega 2560 kept GRBL from starting and the console stayed silent. A network (TCP) connection still sends the soft reset at once.
* **Release DTR after opening the port** (baseCreator v3.7.4): a new choice on the **Connection** page of the device settings (serial port only, off by default) for a board that stays in reset while DTR is set (some Arduino Mega boards on macOS). Leave it off for ESP32 boards (FluidNC, Grbl_ESP32). Thanks to evolentini for finding the problem.
* The dependencies are up to date (lopdf 0.48 in the tests, serde_json).
* **The Linux packages describe the program properly** (also in .rpm): the summary of the .deb is one short line (Ubuntu's App Center showed `??` in place of a dash and moved the last word into the description), and the packages bring AppStream data (`/usr/share/metainfo/io.github.michalsarna.lightcreator.metainfo.xml`): the software centres (App Center, GNOME Software, KDE Discover) show the licence, the authors, the links and the day of the release of the installed program. The page of a .deb file that is not installed yet still says “unknown”: App Center and PackageKit do not read these fields from a file.

## v1.4.1

* **Tools greyed out when no drawing is in front** (baseCreator v3.7.1): while the preview, the G-code, the camera, the product preview or another tab that is only looked at is in front of the pane used last, the tools on the left, the arrange bar on the right and the colours of the layers are greyed out and do nothing. A click anywhere in a pane (not only on its tab) makes it the pane used last, so a click in a drawing brings the tools back.
* **Zoom buttons in the product preview**: the usual bar in the lower left corner of the picture (zoom in, zoom out, the whole product, with the scale).

## v1.4.0

* **Product preview** (**View → Product preview…**, baseCreator v3.7.0): a tab that shows the drawing on a product from a plugin of a new kind, **product previews**. The official plugin **T-shirts and hoodies** draws a T-shirt, a sweatshirt or a hoodie (with or without a front pocket, or with a zip) in true size from XXS to XXXL, the front and the back side by side, and on request the sleeves, the hood and the sizes. Choose the colour of the garment and of the objects (black on a light garment, white on a dark one, or a colour for each object), drag the objects of the drawing onto the pieces and resize or turn them; the print areas can be shown and an object that sticks out is marked. Where the objects are is saved with the project (one undo step for each move).

## v1.3.0

* **The window of a project of another program** (baseCreator v3.6.3) has a yellow title bar and three big buttons side by side: **Open here** (green), **Open in …** or **Download …** (blue) and **Cancel** (orange). A project created in BaseCreator opens without the window.
* **A click on the line of the selected object swaps its handles** between resizing and turning / slanting, as a click on a handle does.

## v1.2.9

* **egui 0.38** (was 0.37; baseCreator v3.6.2): the newest version of the library that draws the windows, with eframe and egui_extras. The rows of lists and menus are one point further apart.

## v1.2.8

* **TEST beside START** (blue, baseCreator v3.6.1): the job goes to the laser in the check mode of the controller (`$C` of GRBL): nothing moves, the lines it does not take are reported, and the preview opens and goes on as the controller answers the lines. Moving the slider or pressing Play leaves the preview to you; no job follows the test.

## v1.2.7

* The release uses `softprops/action-gh-release` v3.0.5 (was v3.0.4): a rerun of a release replaces its generated notes instead of adding them twice, and files matched by two patterns are uploaded once. Built with baseCreator v3.6.0.

## v1.2.6

* **The work area counts from the zero of the machine** (baseCreator v3.5.8, v3.5.9): the rulers, the grid (and snapping to it), the pointer position in the status bar and X and Y in Properties count as the G-code does. With the zero at the front left (the GRBL default), 0 is at the bottom left of the work area and Y grows up; with the zero at another corner the numbers count from there, as the device's *Origin* and axis settings say. X and Y in Properties are the corner of the selection nearest to the zero.
* **START is greyed out while a job runs** (its tip says a job is running), as in MillCreator and PenCreator; a second job could not be started on top of the first one.
* **Outline and Outline frame are yellow** in the Control tab: they move the head round the work.

## v1.2.5

* **Program options open at the size that shows all their content** (baseCreator v3.5.7), within the screen, and no longer grow after they opened; a line now stands between the options of projects and the web server.
* **A project of another program says so before it opens** (baseCreator v3.5.6): a `.cre` created in another of the programs (LightCreator, MillCreator, PenCreator, BaseCreator) opens after a window with **Open in …** when that program is installed on the computer, **Download …** (its part of the page of the programs) when it is not, **Open here** and **Cancel**. **Don't show again** switches the window off; **Settings → Program options → Projects of other programs** switches it on again. Recovered unsaved work opens without it.
* **LightCreator is a program of `.cre` files**: the Windows installer registers the project files (the program installed last has them; uninstalling leaves them with another program that has them). On a Mac LightCreator declares the project files and opens a project double-clicked in the Finder, also when it is already running; on macOS and Linux the program takes the files the first time a new version starts.

## v1.2.4

* **The project setup of a new project can be switched off** (baseCreator v3.5.5): **Don't show again** at the bottom of the window, or **Settings → Program options → Project setup**. Off, a new project starts on the work area of the selected machine, as **Skip** leaves it; **File → Project setup…** still opens the window.

## v1.2.3

v1.2.2 was not released (its disk image for Intel Macs could not be made); v1.2.3 brings what it had:

* **The button *Preview…* of the toolbar tells about the objects beside the work area** too, as the menu *View → Preview* does (and as MillCreator and PenCreator do): how many are left out of the job and how many reach beyond its edge.
* **Newer libraries** (baseCreator v3.5.4): i_overlay 9.2.1 (a fix for holes when shapes are joined) and zip 9.9.0.

## v1.2.1

* **A project file shows the icon of the program that created it** (baseCreator v3.5.3): the Finder of a Mac and the file browsers of Linux (the thumbnailer, `lightcreator --thumbnail`) show a `.cre` with the icon of LightCreator, MillCreator, PenCreator or BaseCreator, the creator of the project, in place of the picture of its drawing. The picture stays in the file for the start screen. A protected project keeps the icon of the kind of file.

## v1.2.0

* **The preview of a block or a post in 3D is much quicker**: the jobs of all its faces are kept when another face is shown (they were made again at every switch of the face) and made again only when the project changes. On the test project of six faces the preview of all of them went from 3.4 s to 0.67 s.
* **The project files keep a small picture of their drawing** (baseCreator v3.3.0): the start screen shows it beside the recent projects (and a bigger one over them), the Finder of a Mac shows it as the icon of a saved project, and on Linux the file browsers show it (the packages bring the type of the `.cre` files and a thumbnailer). A protected project keeps its picture inside the encryption.
* **Drawing tools for an AI assistant** (baseCreator v3.3.0): `lightcreator --mcp` is a server of the Model Context Protocol that Claude Desktop, Claude Code and other MCP clients start, to make and change drawings and save them as projects. Only the drawing: no tool reaches the machine, no window opens, protected projects are not opened.
* **A 3D mouse (SpaceMouse) turns, moves and zooms the 3D view** (baseCreator v3.4.0), read without the driver of the maker; nothing happens without one. Not on FreeBSD.
* **The MCP server can be switched off** (baseCreator v3.5.0): *Program options*, *MCP server*, under the web server. Off, `lightcreator --mcp` does not start, and a server that already runs refuses every tool.

## v1.1.6

* **A text no longer vanishes when another font is chosen** (baseCreator v3.1.0): the letters a font does not have (fonts of one script without Latin letters) come from the fonts of the program, and a font of signs (Wingdings, Webdings, Symbol) gives its signs for the letters typed, as in other programs.
* **The list of fonts shows each font**: beside its name, ABCabc written in that font.
* **The question about saving before closing answers to the keyboard** (baseCreator v3.1.1): **Save** has the frame when it comes, so Enter saves; Tab and Shift+Tab (or the arrows) move the frame through Save, Discard and Cancel, and Escape cancels.

## v1.1.5

* **A project chosen again after Machine › Change device… opens on the new device**: on the start screen, a click on the project that is open already (in the list of recent files or with Open…) did nothing; now it is read again from its file on the device chosen, or, when it has unsaved changes, shown with them on that device.
* **The units are after the fields, not inside them** (baseCreator v3.0.9): mm, mm/min, mm/s, %, ° and the others stand beside the number in the layers, the device settings and everywhere else.
* In the device settings **Export…** is light blue and **Cancel** orange.

## v1.1.4

* **The lines the laser answered with an error are red in the G-code tab** (baseCreator v3.0.8), after a job or a check run (`$C`): the code of the error and what it means beside the line, how many there are and the first one over the text, **Next error** brings them into view one after the other and **Clear the marks** takes them away until the next job.

## v1.1.3

* **One element at a time keeps the order of the layers**: the layers are burned in their order, and on each layer its elements one at a time, all the passes of one before the next, the nearest first. Before, each element was burned with all its layers, so a frame on a later layer near the start could be burned before the fill of the first layer.
* **The animation of the preview stops when you click away from it**: a click on the drawing beside the preview, in another window of the program or in another program pauses the lasering, milling or drawing being played; the controls of the preview and the list of speeds do not.
* baseCreator v3.0.6.

## v1.1.2

* **The G-code tab in the colours of the colour scheme**: its background is a shade of the scheme and the words of the G-code take the hue of its accent and hues spread from it, always easy to read.
* **Settings → Program options → G-code editor**: the typeface (Noto Sans Mono, JetBrains Mono, IBM Plex Mono or Fira Mono) and the size of the text of the G-code tab, with a sample; the same in every program.
* **Folding**: an arrow by the number of every line that starts a block (a side, an element, a layer, a pass, a shape, a pass of a shape) folds the block to that line, with how many lines it hides; a click there opens it again.
* **The right button on a stage** of the list: **Fold** / **Unfold**, and **Preview**: a window with only that shape on the material of the whole job, as if nothing else were made, with its length of cut and time.
* **Program options with Save and Cancel** at the bottom of the window; the options scroll above them. Cancel puts back what the options were when the window opened; the typeface and size of the G-code editor are taken only when the window is saved or closed.
* **Objects beside the work area are told**: when the preview opens, the G-code is shown or the machine starts, a note at the bottom of the window says how many objects lie wholly beside the work area (or beside the work areas of the sides or faces) and are not in the job, and how many reach beyond its edge.
* baseCreator v3.0.5 (v3.0.1: the window of the preview of one shape keeps its size; it grew up to the height of the screen).

## v1.1.1

* **The comment of a layer in the G-code starts with `; Layer:`**, as in MillCreator and PenCreator, and keeps all it said: `; Layer: Cut (Line) speed 20 mm/s power 80%`. The start of every layer now goes to the machine with the job, so the time-lapse takes its photo after each layer (it found no layers in a LightCreator job before); a stop (M0, such as turning the material over between the sides) tells the person what to do.
* The G-code tab: a little room over its buttons and on their left; the stage that was clicked is the one lit in the list; a click on a stage brings its line exactly to the top, also far down a long program (many thousand lines down, the text stopped a few hundred lines above it); the preview of the G-code always opens at the start of the text.
* baseCreator v2.9.9.

## v1.1.0

* **The G-code tab** (baseCreator v2.9.7): the numbers of the lines on the left (only shown, never in the file), the name of every shape beside its first line (**Shape 1**, **Shape 2**…) and on the right a list of the **Stages** of the G-code: the start, the sides, the layers, the shapes, the stops and the end. A click on one brings its line to the top of the text.
* The question how the G-code of a job on two sides or more faces is shown or saved: the title in the colour of the scheme, a line over the buttons, a green **Preview G-code** and an orange **Cancel**, both bigger.
* **Offset fills much faster** (baseCreator v2.9.6 and the order of the paths): each shape is filled by itself, on all the cores, and the order of thousands of rings is found without going over every point of every ring at every step. On the performance test project the G-code of six faces took 17 minutes and now takes half a second, the preview 53 s and now 4 s.
* **Only what lies on the work area is burned**: a shape wholly beside the work area is not in the G-code (saved, sent to the machine, the dry run, the diagnostics). A job on more sides takes of every face only what lies on its work area, in a file of its own and in one file for all. A shape that reaches past the edge is still in it, and the check before the start says so.
* **The preview shows only what lies on the work area** (the flat picture, the object in 3D, the cylinder and the toolpaths over the work area): a drawing kept beside the work area is never in it, and the part of a shape that reaches past the edge is cut off there (on a face of a post or a block, at the edge of the face). A project with 1400 big shapes beside the work area took two minutes to show the preview and now takes a moment. baseCreator v2.9.4.
* The wiki (in English, Polish, Simplified Chinese and Korean) describes the line numbers and the stages of the G-code tab.
* baseCreator v2.9.7.

## v1.0.0

* **Password protection of project files** (baseCreator v2.9.0): in **Project setup**, part **Protection**, an owner password (allows everything) and an optional open password. With the open password the project opens, the preview, G-code and the job work and the material and layer settings can be changed, but the drawing cannot be edited, copied, exported or printed. The file is encrypted (XChaCha20-Poly1305, the key from each password by Argon2id); a protected file asks for its password when it is opened or recovered. The recovery files, the parked tabs and the diagnostics zip keep the project protected.
* **Adobe Illustrator import** (baseCreator v2.8.0): the pictures in the file come in as images, a hidden layer is left out, and one Illustrator layer no longer asks how to place it.
* **Protection, after the first tests** (baseCreator v2.9.1): a project opened with the open password can be unlocked with the owner password without opening it again (Project setup, part **Protection**: **Owner password**, **Unlock**; or **Unlock with the owner password…** in the menu of its tab). The menu of a drawing's tab also has **Project information…** and **Project setup…**. A line separates the owner password from the open one, and the open password cannot be typed without an owner password. The password question has a bigger green OK and red Cancel.
* After the last drawing is closed, **Back to the start screen** is on the left (green) and **Close the program** on the right (red).
* A **padlock** before the name of a protected project in its tab (baseCreator v2.9.2).
* The wiki (Settings and Files, in English, Polish, Simplified Chinese and Korean) describes the password protection.
* baseCreator v2.9.3.

## v0.9.10

* **The wiki in Simplified Chinese and Korean** (machine-translated, marked so on every page), linked from the language bar of every page and from the sidebar.
* **Authors in the project file** (baseCreator v2.7.12): the creator keeps the name, the e-mail and the other field; a contributor keeps the name and the e-mail, only the name when the e-mail is the creator's. **Project information** shows the creator's e-mail and other field in rows of their own.
* Dependencies updated (baseCreator v2.7.12 and the newest compatible crates); CI uses the FreeBSD VM action 1.6.0.
* **Eight new languages** (baseCreator v2.7.11): Japanese, Korean, Traditional Chinese, Turkish, Vietnamese, Indonesian, Serbian (Cyrillic) and Bosnian, 38 in all, for the shared texts and the program's own. Simplified Chinese is now named so in the menu. A Korean font (Noto Sans KR, the Hangul letters) is built in. The list of languages scrolls on a short screen.
* **Creator and contributors in the project file** (baseCreator): the first save makes you the creator of a project; anyone else who saves it is added once as a contributor; a save by hand is an edit, at most one a minute for the same person and program (the last 200; automatic saves add none). Each entry has the name, the e-mail and a free text (a company, a website…), the time (UTC) and the program with its version. Set them in **Settings → Program options**, in the **Author** part (**Your name**, **Email**, **Other**); they are the same in LightCreator, MillCreator, PenCreator and BaseCreator. A file without this stays as it was, and older versions keep the record when they save.
* **File → Project information…**: the file (name, folder, size, when it was created and changed), the authors (when the project was created, the creator and the contributors with their e-mail and the rest) and a table of the edits (time, person, program).
* **Program options** in parts separated by lines: the updates, the auto-save, the other options and the author (baseCreator).
* baseCreator v2.7.10.

## v0.9.9

* **FreeBSD** (x86_64): the program builds there and its tests pass (a FreeBSD 15.0 virtual machine in CI); a release has `lightcreator-vX.Y.Z-freebsd-x86_64.tar.gz`. It needs `pkg install libudev-devd libxkbcommon mesa-libs ffmpeg` (see Installation). USB cameras do not work there yet (the camera says so); network (IP) cameras do. Libraries nix 0.31.4 and libc 0.2.191 (the older ones do not build on FreeBSD). baseCreator v2.7.7.

## v0.9.8

* **Windows "N" without the Media Feature Pack** (baseCreator): the program starts (Media Foundation, which the camera needs, is loaded only when a camera starts), the list of cameras is empty and the camera says to install the Media Feature Pack (Settings → Optional features). Before, the program did not start at all on such a Windows.
* baseCreator v2.7.6. Libraries: zip 9.6.1, resvg / usvg 0.50.0, i_overlay 9.2.0, ureq 3.5.2.

## v0.9.7

* **Windows: the program starts without the Visual C++ Redistributable** (the C runtime is linked in; before, a Windows without it reported a missing VCRUNTIME140.dll). The release build checks it.
* **RPM packages** for Fedora and openSUSE (x86_64 and ARM64): `lightcreator-vX.Y.Z-linux-x86_64.rpm` and `-linux-aarch64.rpm` (`sudo dnf install ./lightcreator-*.rpm`), with the menu entry, the icons and ffmpeg. Each one is installed in a Fedora container while the release is built, which must find every library the program and ffmpeg need. The program needs a recent glibc (not RHEL / Alma / Rocky 9).
* Library zip 9.5.1. The build steps use the actions of baseCreator v2.7.1.
* baseCreator v2.7.3.

## v0.9.6

* **The panel of picture styles** (baseCreator): while a picture is selected, the side panel has a tab **Picture styles**, opened by itself when a picture becomes selected. At its top a button as wide as the panel opens Trace image; under it, laid out as the gallery, a small picture of every style (a triangle drawn in it), and a click on one opens Style trace with that style chosen.
* **The pictures of the styles are a third smaller, black lines on white** (baseCreator).
* **Photo editor** (baseCreator): **Arrange → Edit image…**, the menu of the right mouse button, or the orange button at the top of the **Picture styles** tab. A brush, an eraser, a clone stamp and a fill, in greys only, with size, hardness, opacity, tolerance, Undo and Redo (the undo keys work in it while it is open); the drawing changes only on Apply.
* **Convert to image…** (baseCreator): the selected shapes (no pictures among them) as one picture, with a preview, resolution, size, filled closed shapes and line width; **Delete the objects afterwards**, and **Hide the objects** for the preview only. The picture goes on a layer without other shapes.
* **Hide the picture** in the windows Trace image and Style trace (baseCreator): the result alone in the preview.
* baseCreator v2.7.0.

## v0.9.5

* **Geometric polygons** (Arrange → Geometric polygons…, and a new style of Style trace; baseCreator): the dark shape of the picture split into polygons (triangles and quadrangles), more of them where the picture has edges, with a gap between them and round the outline, as geometric (low poly) wall art. Settings: gap between the polygons, number of polygons, follow the edges; another seed gives other polygons.
* **Style trace: the values of the settings are seen in every language** (baseCreator): a long name pushed the slider and its value out of the column; every setting now has its name on a line of its own and the slider under it.
* baseCreator v2.5.1.

## v0.9.4

* **Style trace: V-carve** (baseCreator): lines at an angle of your choice, the width of the lines apart, each cut into pieces whose brightness sets how wide the line is there: thin in the lights, wide in the shadows, as a V-bit cuts deeper and so wider. Each line is one closed outline, smooth or angular. Settings: width of the lines, length of the pieces, thinnest line, angle.
* **Trace image: no long straight lines across the preview** (baseCreator): sharp turns of an outline were drawn as long spikes; the preview and the shapes on the work area are drawn without them (and faster with thousands of outlines).
* baseCreator v2.4.0.

## v0.9.3

* **Adjust image shows its result on the work area at once** (baseCreator): the work area kept the picture as it was before Apply (and before undo), while the project and the G-code had the new pixels.
* **Every Apply button is green** (baseCreator).
* baseCreator v2.3.1.
* **The preview fits its tab**: the playing (button, slider, speed) is in a row of its own with the slider as wide as the row allows; that row, wider than a narrow tab, made the whole tab wider than what is seen, so the picture was cut off on the right and fitted to what was not seen.
* **The preview has the colour under the work area** (of the theme, or the one chosen in the view options) instead of black round the options of the tab.
* **Auto-save options from baseCreator**: the same two rows of the program options as in the other programs (nothing changes in use).

## v0.9.2

* **Offset fill a hundred times lighter, with the same path** (baseCreator): every ring is the outline taken in by its distance, not the ring before taken in again, whose round corners came back as more points every time. The G-code is as much shorter and made at once.
* **Faster drawing of the toolpaths** (the preview, the 3D views of a cylinder, a post and a block, and the Toolpaths button): moves that follow each other are one line, straight runs one piece, points closer than half a pixel and what is out of sight are left out.
* **The toolpaths over the work area are not made again while a shape is being dragged**: the old ones stay until the drag ends.
* baseCreator v2.2.0.
* **Import of EPS and VectorCraft drawings** (File → Import → Import Adobe Illustrator / PDF / EPS / VectorCraft…, or a file dropped on the window): a `.vectorcraft` file (VectorCraft 0.8 and later) with its paths, colours, layers and pictures; an EPS (also with a TIFF preview): the one VectorCraft writes with its pictures, others as PostScript (their paths).
* **The import is the one of the other programs** (from baseCreator): LightCreator no longer has its own copy for SVG, Illustrator / PDF and DXF; the question about the layers of the file is the common one.

## v0.9.1

* **View menu: Preview and Preview G-code**, as the buttons of the main window (as in MillCreator).
* **A drag with the right mouse button moves the view of the editor**, on the work area and beside it (before only the middle button did, or the Pan tool); a right click that does not move still opens the menu.
* baseCreator v2.0.1.
* Updated dependencies (lopdf 0.47, zip 9.5.0).

## v0.9.0

* **Project setup** (File → Project setup…, and the window of every new project): a block of material (width, height, thickness) or a cylinder on the rotary attachment (switched on with its diameter), with a picture of it and its sizes. **Work area is the material** makes the work area as big as the piece; with 2, 4 or 6 sides it is always on and cannot be unticked.
* **Two-sided jobs** (2 sides): side A and side B, each a work area of its own, turned over round the axis chosen; the shapes of the other side show as **ghosts** (faint), which can be clicked to align and snap to but never move. The piece lies at the zero of the machine; the **alignment marks** are a job of their own (a `_marks` file, burned first on the sheet under the material).
* **Posts and blocks**: **4 sides (post)** burns the four long faces of a post a × b, H long, rolled a quarter turn back between them; **6 sides (block)** burns all six faces of a block a × b × c. Each face is a work area of its own, as big as the face; the faces beside it are unfolded round it with their ghosts and the face under it shows through. A click on an unfolded face shows that face.
* **The 3D preview of the burned object**: the piece, the post or the block as a box with what is burned drawn on its faces, the shown face up to the time of the slider; turn it with the mouse and the navigation cube, see its bottom too. The face buttons over the preview **turn the object** so the shown face is up (as the laser sees it), the same as in MillCreator; **Burn colours** draws the burns darker the more power the layer gives. The 3D preview now comes from baseCreator, shared with MillCreator.
* **Save G-code and Preview G-code of a job on several sides** ask how: all the sides in one file with a stop to turn the object (with what to do and to focus the laser on its top), one file without stops, or a file for each side (`_A` … `_F`); the preview in one tab or a tab for each side.
* **Rendering quality** (Settings → Program options…): a slider from 1 (quick) to 5 (sharp) for how fine the previews are drawn (the round of a cylinder on the rotary and its lines).
* **The start window of the project setup** in every program: the green **Apply** and the blue **Skip** are bigger, in the middle at the bottom under a line; the pictures are bigger and in the middle. **Skip** or closing the window gives a project on one side as big as the work area of the device.
* **The work area of the device stays its own**: a project on several sides no longer changes the work area kept in the device profile, and saving the device settings no longer takes the work area of the face away from the project (a device whose work area was changed that way by an earlier version must be set right once in Device settings).
* **The switch of the sides and faces** over the work area has the colour of the theme.

## v0.8.7

* **Web server and API** now come from baseCreator and are the same in every program; LightCreator stays on port 8765, MillCreator uses 8766, PenCreator 8767 and BaseCreator 8768, so all of them can run on one computer.
* **Preview with a rotary:** the 3D cylinder draws the end turned to the viewer (the hidden one covered the burned lines before).
* **File dialogs:** rfd 0.18.

## v0.8.6

* **Time of a job** planned as the controller does it: the acceleration, the slower corners and the look-ahead (device settings: acceleration of X, Y, Z and junction deviation).
* **Leads** of the closed outlines of Line layers: a short line or arc from the waste side and an overlap past the start, so the mark where the laser starts is not on the part.
* **No-go zones** (device settings): moves with the laser off go round them, a burn in one blocks the job. **Add as no-go zone** in the right-click menu and in Arrange makes zones of shapes; a **No-go zones** tab of the side panel lists them while there are any; **Machine → No-go zones…** opens their page.
* **Nesting by the real outlines** (a small part in the hole of a big one) and what does not fit onto **new sheets** in tabs of their own.
* **Preview with a rotary attachment:** the job on the workpiece as a **3D cylinder** (turn it with the mouse) or **flat**; also **View → Cylinder in the preview (rotary)** and **View → Dimensions in the preview**.
* **Closing the last drawing** asks whether to close the program or go back to the start screen.
* **Menus:** Laser → Layer presets…, Preview G-code; the right-click menu has Auto-join, Close path, Dogbone corners, arrays and nesting.
* **Help:** the quick guide (F1) has the new tools; `TESTS_ON_DEVICES.md` lists the machines the program is confirmed on.

## v0.8.5

* **Recording tab:** a new tab of the side panel with a panel for each camera of the device, named after the camera: **Take a photo**, **Record video**, the **Time-lapse**, the **Video format**, the **Folder** and the way its **Camera view** opens. Each camera records on its own, with its own settings kept with it; a camera that records and is not shown reads its own picture. With more than one camera the names of the files have the camera in them. The camera view keeps only the buttons: a photo, a video, the time-lapse started and stopped.
* **Time-lapse photos with the head moved aside** (on the Recording tab): during a job each picture of the time-lapse stops the job at the next line, the beam goes off, the head goes to a place you set (machine coordinates, **Use the current position**), waits a moment, takes a new picture, comes back and the job goes on. With GRBL and Smoothieware, which say when the machine stands still.
* **Split long lines** (on the Recording tab): long straight cuts are sent as 2 to 256 shorter lines, each at least a set length, so a job can stop sooner and its progress moves more evenly. The path stays the same.
* **Help:** the wiki describes the Recording tab, the photos aside and the split lines.

## v0.8.4

* **Style trace:** **Arrange → Style trace…** (also in the right-click menu of a picture and in **Properties**) draws a picture again as lines in one of 19 styles: squiggle, sawtooth, springs, spiral, waves, halftone circles, etching, squares, needles, Truchet tiles, contour lines, Hilbert curve, stippling, one continuous line (TSP), triangles and cells, line art, flow lines, sketch and scribble. A live preview, the settings of each style, tone (black and white point, gamma), a random pattern for the random styles, and the layer the lines go on. The lines go on the first empty layer in the **Line** mode and are burnt as lines; the picture stays on its own layer. A layer that already holds shapes keeps how it works.
* **Help:** a new wiki page **Style Trace** (**Obrysuj w stylu**).

## v0.8.3

* **Help:** the README and the wiki list the machines LightCreator has been tested on (a Sculpfun S9 diode laser on GRBL).
* The shared core of the programs is up to date (baseCreator v1.82.1).

## v0.8.2

* **G-code in the units of the machine:** a device set to inches gets **G20** and every length and feed in inches; a device in millimetres **G21** and millimetres. Before, every program was written in millimetres whatever the device said: check the units of your devices before the first job.
* **Units of the program:** **Settings → Program options… → Units** shows lengths in millimetres, centimetres, metres, inches or feet, or as the device. They are used by the sizes in **Properties**, the ruler, the **Dimensions** and the preview. The device window offers millimetres or inches, the units of the controller.
* **Both units** when the program and the machine count in different systems: the dimensions and the ruler show **25.4 mm [1.000"]**.
* **Texts and help:** other programs are named only where their files are read or written.

## v0.8.1

* **The preview** draws with deeper colours, so light layer colours show on a light work area.
* **Dimensions:** a button next to **Toolpaths** shows the drawing as on a technical drawing: the width and height of the whole and of every outline (the outside and the holes), and the diameters of the round ones, the same ones named once (**4 × Ø 6**). The preview has a **Dimensions** button too.
* **Ruler (M):** a new tool. Drag or click two points for the length, ΔX, ΔY and the angle. It snaps to nodes, to the middles of segments and to the centres of circles and ellipses. A click on a straight segment gives its length; on a circle its radius and diameter; on an ellipse both radii; on a curve its length, and for an arc of a circle the radius drawn from its centre.
* **Right click with a tool** is a double Escape: back to selecting. In node edit a right click on a node or a segment opens the menu of the node bar.
* **Node bar:** the keys are in the names (**Break (B)**); **Smooth** has the key **G**; the radius stands after **Round (R)**; **Open / close** is gone (Break opens, dropping an end on the other closes).
* **Shift** draws a circle with the ellipse tool and a square with the rectangle, also while the shape is being drawn.
* **Several objects selected:** each one has a thin dashed frame of its own.
* **Objects of a layer that is not made** are faded clearly towards the work area.
* **The preview:** its options are buttons, light blue while they are on.
* **A drag that went on after the button was let go** (an object, a slider or a colour following the pointer) is ended.
* **TIFF pictures** (`.tif`, `.tiff`) are read like the other pictures.
* **Device window:** **Connection** is the second page, after **General**.

## v0.8.0

* **Files of LightBurn and MillMage, both ways:** checked against the same drawings saved by LightBurn 2.2 and MillMage 0.9.
  * **Import:** MillMage projects (`.mage`, **File → Import → Import LightBurn / MillMage project…**, the file window and drag and drop), the Illustrator files of the old PostScript kind that LightBurn writes, and the pictures inside an SVG (on the active layer). DXF of both kinds (current and R12, *legacy*) and LightBurn projects were read already.
  * **Export:** **File → Export → Export DXF…** (the current kind, as LightBurn writes it), **Export DXF R12 (legacy)…**, **Export Adobe Illustrator…**, **Export LightBurn project…** (`.lbrn2`, or `.lbrn` when you name the file so; with the mode, power, speed, passes and interval of each layer) and **Export MillMage project…**. **Export SVG…** keeps the pictures now. Pictures go into SVG, LightBurn and MillMage files; DXF and Illustrator have no room for them.
  * A LightBurn path closed by a curve into its first point came in slightly flattened there; fixed.
* **Auto levels** in the image import window changed nothing on a real photo (it has a black and a white pixel somewhere). Now the outer 0.5 % of the pixels on each side are left out, and while it is on the two sliders of **Levels** are locked and show the range found in the picture.
* **More controllers:** GRBL-M3, GRBL-LPC / Gerbil, Snapmaker, LinuxCNC (the job is saved as a file for LinuxCNC to run) and G-code commands of your own for the laser on and off.
* **Project file:** the machine part keeps only the name and the work area X/Y/Z; older files still open. Opening a project made for another work area says so.
* **Preview:** **Work area colour** in the bar of the preview (**Automatic** brings back the colour of the editor).

## v0.7.0

* **The camera view** is the shared one of the three programs now: it works as before (separate window, side tab or tab of the work area, zoom bar), and its window has the bar of the main window.
* **Paste a picture:** Ctrl/Cmd+V or **Edit → Paste** with a picture in the clipboard (a screenshot, a picture copied in a browser) opens the image import window with it. Shapes copied in the program are still pasted as shapes, unless a picture was copied after them. On Windows and Linux Ctrl+V over the drawing pastes the copied shapes again.
* **Image import window:** it keeps its size (in Polish it grew to the width of the screen), and the picture zooms and moves as in the trace window.
* **One zoom bar for every picture:** zoom in, zoom out and the whole picture, with the zoom, in the lower left corner of the preview, the trace and import windows, the G-code viewer and the camera view; in the preview it also fits all the objects (the fit icons left its title line).
* **Node editing:** keys D delete, I insert a node, L line, S curve, C corner, R round, B break the path at the node (also a new **Break** button); a node dropped onto another one joins them (the ends of a path close it, neighbours merge, the ends of two paths make one).
* **Properties:** arrows of their direction before W and H. **Font list:** the arrows go through the open list and change the font; ten fonts are seen.
* **Secondary grid:** drawn only at a zoom of more than 200 %.
* **Windows of their own** (a tab taken out, the camera) have the bar of the main window and square corners.
* **grblHAL and FluidNC:** the start-up line of grblHAL is known (no wait after connecting), its build info is read whole, and the Control tab shows **Not homed** and the tool in the spindle.

## v0.6.2

* **Copy and paste with other programs:** a text field takes what you paste from another program, and **Copy** on a message reaches other programs. The builds had no access to the clipboard of the system, so this worked only inside the program.
* **The address of a camera:** new lines and spaces around a pasted address are cut, and the settings of a device cannot be saved while a camera has no address.

## v0.6.1

* **USB keyboards and pads:** **Machine → Control devices** connects a keyboard and any number of pads, each with its own keys for the moves, Stop, Pause, Home and the air and a low-power beam while a key is held. A machine can have its own device; otherwise it uses the default one. The devices are common to LightCreator, MillCreator and PenCreator and are kept in the backup. Only the window in front takes the presses, and a move lasts while the key is held.
* **New colour schemes:** Superman, Batman, and Joker in a dark and a light version.
* No more compiler warnings when building.
* **Cameras:** the camera of the computer now works in the released programs (it was left out of the builds, so it said this version cannot use it); macOS asks for the permission.
* **Messages can be copied:** select the text of a message or the status line with the mouse, or use **Copy** on the right button.
* **macOS:** when the system blocks a controller or a camera on the local network, the message says where to allow the program (*Privacy & Security → Local Network*).
* **Edit → Copy and Paste** of the menu work in a text field; they copied and pasted shapes of the drawing.

## v0.6.0

* **Camera overlay:** it is now the shared one. Corners, opacity and the USB or network camera stay as they were, also in old profiles. The corner handles are square, a GIF can be loaded too, closing the window turns the handles off, and changing the tab or opening a project stops the USB camera.
* **One quick guide:** the sections on the window, drawing, import, the gallery, the machine and the keys are the same in every program (F1). In Polish the guide uses the Polish names of the menus, and a test checks them.
* **Backup:** the zip now holds your layer presets. Restoring puts them in place of the current list; an older backup without them leaves the list alone.
* **Start** is the word *Start* in every language.
* In Polish, *Export* in the File menu is *Eksportuj* and *Opacity* is *Przezroczystość (krycie)*, as in the other programs.

## v0.5.9

* **Layer presets:** **Save preset…** and **Load preset** above the settings of a layer keep its way of burning under a name and put it on the active layer later, in the same window as in MillCreator and PenCreator. Check a preset on a piece of scrap, as the same power gives a different result on another laser.
* **Fix:** a job started right after **Check the program** (the option on the Advanced page) could stay at 0 lines: leaving check mode restarts GRBL, and the first lines were lost. Nothing moved.
* **Fix:** five messages of the check of the program were always in English.
* **Fix:** some marks showed as empty boxes: the error mark in the check before the job and the mark in front of the explanation of an alarm or error in the console.

## v0.5.8

* **Machine menu** the same as in the other programs: **Firmware settings ($$)…**, **Diagnostics and statistics…** and **Check the program** are new in it.
* **Diagnostics and statistics:** the inputs of the controller, the jobs, the running time, the alarms and errors of the machine, and the maintenance counters, in the window the other programs have. The zip of diagnostics also holds the settings of the controller and the program.
* **Check the program** (GRBL): the controller goes through the job in check mode, nothing moves and the lines it does not take are reported. The Advanced page of the device can ask for it before every run.
* The quick guide named three entries in the wrong menu; a test now checks every entry it names.
* A project with a camera overlay now opens with its picture in MillCreator, PenCreator and BaseCreator too.
* The Grid array window is the shared one, and the lock icon is the same as in the other programs.

## v0.5.7

* **Console:** the **Up** and **Down** keys in its field go through the commands you sent from it, and only those. Your commands have a colour of their own. **Settings → View options…** has the font size and the colours of the console (baseCreator v1.62.0).
* The text tool now comes from the shared code of all the programs; it works as before, but its section stands above the choice of the layer in the Properties tab (baseCreator v1.63.0).

## v0.5.6

* **The same file formats in every program** (baseCreator v1.60.0): *File → Import* and *File → Export* are now one list in LightCreator, MillCreator, PenCreator and BaseCreator. LightCreator had them all, so nothing changes here: *Export PLT / DXF…* stays the job of the laser, with its hatching.
* **Plugins:** a plugin that names a program this version does not know yet is no longer taken for a broken one (baseCreator v1.59.0).

## v0.5.5

* **Safety: only ASCII goes to the machine** (baseCreator v1.58.0). GRBL takes every byte above 127 for a command of its own, even inside a comment: a Polish letter in the notes (ń ends in 0x84, the safety door) could stop the job or change the speed. The letters lose their marks (ń → n) in what is sent; a line longer than the buffer of GRBL no longer hangs a job.
* **More comments in the G-code:** where every object, layer, path and fill starts and ends, the settings of every layer, the job and its end.
* **About:** the list *Made with* fills the window, however tall it is made (baseCreator v1.58.1).
* **Festive icons and colour schemes** end on the last day of the holiday: Halloween on 31 October, Christmas on 26 December, the New Year on 1 January, Easter on its Monday.
* The menu title **Machine** has an icon like the other titles (baseCreator v1.57.0).
* **Wiki:** a new page **Panes and Tabs**: how to work with panes, tabs and windows of their own, and with the right panel.

## v0.5.4

* **The same menus as MillCreator and PenCreator** (baseCreator v1.56.0): File · Edit · Insert · Arrange · View · **Machine** · **Laser** · Settings · Help, the standard entries in the same order. The old *Laser* menu is split: **Machine** has the device, calibration, ser2net, frame and start; **Laser** has **Materials…** (moved from Settings), **Preview window…** (Ctrl+Shift+P) and **Export G-code…** (Ctrl+E). The keys of the menus work in the window menu bar and on macOS too.
* **Overlay:** the picture, its corners and its opacity are saved in the project file; **View → Overlay from…** (was *Camera overlay…*); the **Overlay** button opens that window when no overlay is shown and switches a shown one off.
* **The bar over the work area:** *Preview G-code* and *Save G-code* stand right after the buttons that show things.
* **Camera:** `udp://`, `rtp://` and `rtmp://` addresses; **Use UDP for RTSP** and **Low latency** (off by default); **Video format** *Automatic* (copies the stream of an IP camera into an MP4 file, no decoding, no encoding), *MP4* or *AVI*; a stream that gives nothing for 20 s is opened again.
* **The G-code text tab follows the project** (save, notes, device G-code settings, postprocessors) as long as it has no edits by hand; *Make again* is green; a window of a tab no longer shakes.
* **Keyboard jog:** with *Keyboard* on in the Control tab the arrow keys move the machine (the editor took them before).
* Fixed and translated texts; the Layers tab calls the air column *Air assist*.
* **Wiki:** a Menus page, a detailed Quick Start, and every page checked against the program.

## v0.5.3

* **Panes made of tabs:** every pane has a bar of tabs (no list to choose from); tabs are dragged between panes or moved from the right-click menu; the last tab closed closes the pane; nothing is opened twice (a project that is open is shown by its tab). **Preview G-code** is a tab with the G-code as coloured text that can be edited (it asks to save the edits when closed). The preview has a zoom slider; the preview, the G-code text and the camera can go to a window of their own. The About window has the home page and a list of the credits. baseCreator v1.51.0.
* **Preview opens in a pane** (never also in a window of its own); a window of a tab (preview, G-code text, camera) stays where it was put instead of sliding down.
* **Camera files:** pictures and videos go to the folder `camera` next to the project file (`camera00`, `camera01`… when it is there already), and their names start with the project file name.
* **Notes of the project** (the Description tab) are written at the start of the G-code as comments.
* **Show variable names** (*View options*, off by default): the name of the variable beside the label of a field that has one; a click copies `{name}`. baseCreator v1.49.0.
* **G-code of the file:** *Very start of the file*, *Very end of the file* and **Own file format** for controllers (decimal point after whole numbers, `%` lines, the dwell word, line numbers, no comments), and `{variables}` in the own G-code boxes; all off by default, the file is the same as before. baseCreator v1.48.0.
* **Layer names** beside the colours (*View options*, off by default), **Preview G-code** next to *Save G-code* (shows the program without saving it) and *Preview G-code after saving* (off by default). baseCreator v1.47.0.
* **Split view:** the work area in up to three panes (the active drawing, another open drawing to look at, the preview, the G-code analysis, the camera), side by side or stacked, and a pane can go to a window of its own on another monitor. The layout is remembered. baseCreator v1.46.0.
* **About window:** thanks to Jakub (CNC KpK) for the ideas and suggestions for improvements, with a link to the channel. baseCreator v1.45.0.

## v0.5.2

* **Insert menu:** the tools of the left palette that insert objects, the generators of plugins and the online clipart as menu commands.
* **Plugins:** the check for newer plugins at the start is on by default, and a window lists the plugins that are out of date (**Update all**, **Plugins**, **Later**).
* **Camera:** **RTSP** streams (decoded by ffmpeg, which the packages bring), **Take a photo**, **Record video** (Motion-JPEG AVI) and a **time-lapse** every N seconds or after each layer of the job, all into a folder you choose; a recording goes on while the camera view is closed. baseCreator v1.44.0.

## v0.5.1

* **Postprocessors:** any number can be on at once; they run in the order they were ticked, and the status bar names them joined by `+`.
* **Trace image:** zoom in, zoom out and reset-view buttons; the *Trace* button is green.
* The wiki is up to date with the design tools, DXF import and the Arrange commands. baseCreator v1.40.0.

## v0.5.0

* **DXF import:** File → Import → Import DXF… (also Open and drag and drop): lines, polylines with bulges, arcs, circles, ellipses, splines and blocks, in millimetres by the unit of the file, with the layers of the drawing on the layers that have no shapes yet and the pieces of line joined into closed paths.
* **Shape commands:** **Auto-join paths…**, **Close path with tolerance…**, **Dogbone / T-bone corners…** and **Export selection as SVG / DXF…**.
* **Design tools:** a **circular array**, **copy along a path**, **text on a path**, **trim by shape**, **remove duplicates**, **break apart**, **simplify**, **serial text** (counting or from a CSV file), **barcode / QR code**, **nesting** by boxes and a **Measure…** window, in the Arrange menu.
* Updated dependencies. baseCreator v1.39.2.

## v0.4.0

* **Preview as a tab:** the preview window has a button in its title line that pins it as a tab of the work area, next to the drawings and the camera view; the tab has a button that makes it a window again, and its cross closes the preview.
* **Plugins:** every plugin that has something to set (a G-code postprocessor, for example *G-code tools*) has a tab of its own in the right-hand panel; the postprocessor is no longer chosen in the Plugins window. The official plugins are translated into Polish, German, Italian, Finnish, Chinese and Hindi.
* **Import / Adjust image:** the dialog follows the size of the window, with Import / Apply and Cancel at the bottom, and a new **Levels** column: a histogram of the greys with two sliders for the range (everything darker than the left one turns black, everything lighter than the right one white).
* **Trace image:** the dialog follows the size of the window; the preview zooms with the scroll wheel (about the pointer), moves by dragging and shows the whole picture again on a double click, so that the outlines can be looked at on the bitmap.
* **Tool palette:** when the window is too low for it (Full HD with the taskbar showing), the buttons of the palette grow smaller instead of the palette scrolling.
* **Help → Export diagnostics (zip)…:** one zip to attach to a bug report: version and system, the device (passwords in addresses hidden), the settings (without the web server key and the recent files), the console of the machine and the open project.
* Updated dependencies. baseCreator v1.34.1.

## v0.3.9

* **Burn one element at a time, or only the selection:** two options in the Control tab, under Outline / Outline frame (this session only, not saved; they can be used together). **One element at a time** burns each element, a group (even over several layers) or a shape that is in no group, completely, with all its layers and all their passes, before the next one, the nearest element first. **Selection only** burns just the shapes that are selected on the work area when the G-code is saved or the job is started. Both change the G-code, the preview and the time estimate.
* **Camera view:** there is no floating window any more; the view is a separate window, a tab of the side panel or a tab of the work area, next to the drawings, and each camera opens its view the way it was left. The picture is fitted to the window up as well as down, in steps of 0.01 so that it does not tremble; while a separate window is resized the picture stands still and the window is cut to the picture afterwards (no empty strip under it). A stream that is not drawn is stopped.
* **Windows:** the pop-up windows (settings, plugins, materials, preview...) are moved only by their title line (the pointer is a hand there, a normal one over the icons) and no longer stick to the pointer after a click. The buttons of the device window and of the other dialogs stand at the foot of the window under a line, the lists of the library, materials and plugin windows fill their window, and the device settings have their pages as tabs on top, like in MillCreator.
* **Jogging:** jog, jog cancel, Home, Unlock, Pause and Resume follow the GRBL version of the Connection page; hold to move is only for GRBL 1.1 and newer.
* The logo on the start screen is 50 % bigger.
* The tests run the generated jobs against the real GRBL firmware (a simulator) in CI.
* baseCreator v1.30.0.

## v0.3.8

* **GRBL versions:** the Connection page of the device has a *GRBL version* choice: 1.1 or newer (the default), 1.0, 0.9, 0.8 or 0.7 or older. The older boards report the position in their own format and have no `$J=` jog (the program jogs with ordinary moves); GRBL 0.7 has no real-time commands (no status, Pause, Home or Unlock) and cuts lines longer than 49 characters. A servo pen lift (`M3 S…`) works with every version.
* The firmware settings table, the quick guide and the clipart window no longer grow to the height of the screen.
* baseCreator v1.24.0.

## v0.3.7

* Small refinements to the look of the program.
* baseCreator v1.22.0.

## v0.3.6

* **Tabs of open drawings:** *New* opens a new tab (at most 10) instead of replacing the drawing; each tab has its own undo, view and file, a dot marks unsaved work, **Ctrl+1…9** (0 = the last) switch tabs and **Ctrl+W** closes one. Closing the program goes through the tabs one by one and asks about each unsaved one; every tab has its own recovery file; closing the last tab closes the program.
* **Control tab** like in MillCreator and PenCreator: Home, Unlock, Pause and Resume in a block of 2 × 2 with coloured icons (also in the Device tab), a wide START and a **STOP** that is live only while the machine works, then **Outline** (the laser follows the line that wraps all the shapes, like a rubber band) and **Outline frame** (the box round them) with icons, then the position, the jog buttons, Speed, and the options that were in the Device tab (Start from, Frame power, Live laser position).
* The bar over the work area keeps the editing controls, the views (Toolpaths, Preview…, Camera view, Overlay), the size of the selection and **Save G-code**.
* The ring round the active layer colour is no longer cut off; the Generate shape… and Import windows of plugins keep their height instead of growing to the height of the program window.
* `Fit work area` / `Fit all` moved to **Ctrl+Shift+0** / **Ctrl+Shift+9** (Ctrl+0…9 switch tabs).
* baseCreator v1.20.1.

## v0.3.5

* **G-code viewer from the start screen:** the **View G-code file…** button (or a dropped file) opens the viewer straight away, without starting a project; closing it returns to the start screen. The viewer itself is now shared with MillCreator and PenCreator.
* **Navigation cube** (like in FreeCAD) in every 3D view, i.e. in the G-code viewer and in the 3D view of a plugin's import window: click a face, an edge or a corner to look from there, the arrows turn the view by 15°, drag the cube to rotate.
* The edge of the side panel no longer lights up and takes the drag while the pointer is over a window; the list in the Plugins window is not taller than its window.
* `examples/`: a small badge as a project (`badge.cre`) and its G-code.
* baseCreator v1.17.0.

## v0.3.4

* **G-code viewer:** *File → View G-code file…* (or drop a `.gcode`, `.nc`, `.tap`… file on the window) opens a view over the whole work area that shows the toolpath: flat for a laser file, in 3D when Z changes. Zoom with the wheel, pan by dragging, rotate in 3D, **Reset view**; rapid moves can be hidden, 3D paths coloured by height; size, cutting length and an estimate of the time are shown.
* **Materials window:** a place to manage materials and their layers, with export and import of materials; a material has a colour (a swatch in the Layers tab and in the list) and a layer has a description (saved in the project, shown in the tips).
* **Layers list:** a mode column (an icon with a menu) before the speed column.
* **Illustrator / PDF import:** asks whether to put the paths on layers by colour or by the Illustrator layers.
* **Plugins:** the import window has a form, a preview and a 3D view; the generator window has a preview and pictures and closes after *Create*; a field of a form can be shown only for some choices. Plugins can import a KiCad board (`.kicad_pcb`), Gerber, EAGLE and EasyEDA boards, and make boxes with finger joints for a laser (from the official list).
* **Device tab:** uses the shared XY jog pad; the dithering methods come from baseCreator (no change in the result).
* The materials window no longer grows to the height of the screen.
* egui / eframe 0.37; baseCreator v1.15.0.

## v0.3.3

* **Properties tab:** the buttons **Adjust image…** and **Trace image…** of a selected picture come from the shared editor (the same as in MillCreator and PenCreator).
* baseCreator v1.5.0.

## v0.3.2

* **Shared tools:** the operations on shapes (union, intersection, subtract, exclusive or, offset shape, round corners, convert to curves) and the right-click menu now come from the editor of baseCreator, the same as in MillCreator and PenCreator. The menu looks and works as before.
* baseCreator v1.4.0.

## v0.3.1

* **Alarm window:** an alarm of the controller, or an error in the middle of a job, opens a big window that says what happened, with a red **STOP** and an orange **UNLOCK** button; it goes away by itself when the alarm is cleared.
* **Side panel:** the tabs can be dragged into another order (remembered, also in backups), and a button collapses the panel to a narrow strip with the tab names written vertically; a click on a name opens the panel on that tab.
* **Layer bar:** more room between the colours and at both ends, so the outline of the first one is not pressed against the arrow.
* baseCreator v1.2.0.

## v0.3.0

* **Layer bar:** the selected layer's outline is no longer clipped, and the bar ends exactly at the work panel (not under the right panel).
* **baseCreator v1.1.0:** windows keep their size, double Esc selects the Select tool, and the shared texts have new translations.

## v0.2.9

* **Layer bar** under the editor, the same in all programs: one row of **64 layer colours** (arrows or the wheel scroll it; a dot marks layers with shapes). A click puts the selected shapes on that layer (or, with nothing selected, makes it the layer to draw on); a double click opens its options. One palette in all programs. Projects with fewer layers open with the rest added.
* **Autosave and recovery:** the temporary file for a project without a name is now one fixed file, offered as a big **Recover** button on the start screen after a crash, and removed at the first save (the interval and the switch are still in the program options).
* **Ctrl / Cmd** click and drag add to the selection, like Shift.
* Two new buttons at the bottom of the tool strip: **Generate shape** (plugins) and **Online clipart**.
* **Plugins:** an official list (Settings → Plugins… → Official plugins) with Install / Update; the Plugins window no longer grows to the height of the screen.
* The colours of the layers are no longer LightBurn's: the shared palette (an SVG or PDF import puts a colour on the nearest layer).
* **Security:** plugin zips are installed from exactly the bytes that were checked, with real size limits; backups are restored with limits; temporary files (print, ser2net) are private; rustls 0.23.46 (four advisories); build actions pinned.
* macOS releases are only the `.dmg` (no more `.tar.gz`).
* baseCreator v1.0.0.

## v0.2.8

* **Official plugin list** (Settings → Plugins… → Official plugins): all plugins of the repository *baseCreator-plugins* (also those for other programs) with **Install** and **Update**, checksum check, and a switch to look for updates at the start (off by default). A fractals plugin (Sierpinski, Koch, Hilbert, dragon curve, Pythagoras tree) and more are in the list. Guide for authors and the way to send a plugin: the plugins repository.
* baseCreator v0.9.9.

## v0.2.7

* **Plugins** (Settings → Plugins…): packs without code (clipart, presets, translations, data files), importers of other file formats, generators of shapes with a form and G-code postprocessors; scripts (Rhai) run in a sandbox, the output of a postprocessor is checked and controller commands are refused. File → Import → *Import with a plugin…* and *Generate shape…*. Shared with the other programs on baseCreator; see the Plugins wiki page.
* baseCreator v0.9.8.

## v0.2.6

* **Import of UGS Designer files** (`.ugsd`, File → Import → Import UGS design…, also drag and drop): shapes, rounded rectangles, ellipses, text and pictures; every way of cutting of the file (cut type, depth, feed, spindle speed) becomes a layer (outline or fill); milling feeds and depths are not used by the laser. Hidden objects are drawn too.
* **Imports (LightBurn and UGS) are really imports now:** the shapes are added to the open drawing, selected and can be undone with one step; the layers of the file are used only for layers that have no shapes yet. They no longer replace the project or appear in the recent files.
* baseCreator v0.9.7.

## v0.2.5

* **Start from line…** (Laser menu): starts a job in the middle; the laser is first brought into the state the program has at that line.
* **Calibration…** (Laser menu): steps per millimetre and squareness of the axes.
* Alarms and errors of GRBL are explained in the console and the status bar, in 30 languages.
* **Copies of the settings of the controller** are kept with every profile: one at the first connection and again whenever the settings differ from the newest copy, with a message saying what changed; make, restore and delete them on the Firmware page. They are part of the backup of the program.
* baseCreator v0.9.6.

## v0.2.4

* No more moving of settings from the old per-program folders (v0.2.3 did it once); the shared folder is simply used. baseCreator v0.9.5.

## v0.2.3

* One data folder for all programs: `baseCreator` (macOS `~/Library/Application Support/baseCreator`). The clipart gallery is now **shared** by LightCreator, MillCreator and PenCreator; settings, device profiles, materials and tools stay separate per program in `apps/<program>/app.ron`.
* The first start after the update moves the old settings and pictures into the shared folder (the old folder is left untouched, identical pictures are not duplicated). `BASECREATOR_DIR` selects another folder.
* The gallery index is written safely and re-read, so two programs open at once do not lose each other's pictures.
* Restore from backup no longer overwrites the shared gallery: the settings are replaced, the pictures are **added** (nothing is lost, nothing is doubled). A backup made by another program is refused. The zip and its dialogs now come from baseCreator, where MillCreator and PenCreator use the same ones.
* baseCreator v0.9.4.

## v0.2.2

* The Console tab now comes from baseCreator (v0.9.2), where MillCreator and PenCreator use the same one; it looks and works as before.

## v0.2.1

* An unused import left a compiler warning; it is gone.
* baseCreator v0.9.1.

## v0.2.0

**Interface** (for all three programs)
* The pointer is the tool's only over the work area (crosshair, text cursor and so on); outside it, it is the ordinary pointer.
* The line that resizes the side panel lights up red and gets thicker under the pointer, so it is clear that it moves.
* In the Layers tab the line between the list of layers and their options is dragged up and down to change the size of the list; it lights up the same way.

**Internal**
* The serial / TCP link to the controller (streaming, status, jobs) and the controller types (`Controller`, `Connection`, `Rotary`) now live in baseCreator (v0.9.0), where MillCreator uses them too.

## v0.1.10

**Start screen**
* The start screen looks and works like the one of MillCreator and PenCreator: the list of devices on top, then **New**, **Open…** and the recent files. The buttons of the device section are centred: *Add device…*, *Edit…*, *Duplicate* and *Import…* in the first row, *I have no device* in the second; *Export…* and *Delete* are in the window of *Edit…*.
* *I have no device* makes the Dummy and selects it. **New**, **Open…**, a recent file and a dropped file start the project with the selected device, or with the Dummy when there is none; a file that cannot be opened keeps the start screen. The first-run setup window no longer opens by itself and cancelling it no longer quits the program.
* Two new texts in 30 languages; the quick guide and the wiki follow.

**Internal**
* baseCreator v0.8.1 (`centered_row`).

## v0.1.9

**Projects**
* LightBurn projects are imported with **File → Import → Import LightBurn project…** instead of **File → Open**; dropping the file on the window still works. An import is not added to the recent files.
* The **Description** tab now comes from the shared baseCreator (0.8.0), so MillCreator has the same tab and the same text in the shared `.cre` project file.

**Devices**
* *I have no device* is the same in the start screen and the *Add a device* window (v0.1.8).

## v0.1.8

**Projects**
* The project file is now the shared `.cre` of baseCreator (the same file MillCreator uses). Each program keeps its
  own section and leaves the sections of the other programs untouched, so a project passes between them without losing
  anything. The old `.lcr` files are no longer read.
* The project keeps a snapshot of the machine it was made for (name, units, controller, work area, speeds). When it is
  opened with a device that differs in controller, work area or machine zero, a warning is shown.
* LightBurn projects (`.lbrn2`, `.lbrn`) can be opened with *Open* or by dropping them on the window: shapes, rounded
  rectangles, ellipses, polygons and stars, paths with curves, text as outlines, bitmaps and groups, with the speed,
  power, passes and interval of the layers. The project opens as a new, unsaved document on the selected device. What
  cannot be used (for example variable text or QR codes) is listed in a message.

**Devices**
* *I have no device* (on the start screen and in the *Add a device* window) makes a plain device called Dummy with the
  default work area and speeds and opens the editor, so a project can be prepared without a machine.

## v0.1.7

**Under the hood** (no change in what you see, apart from the details below)
* The Properties sections, the pieces of the control bar and the status bar, the start screen header, the window icon
  and the clipart gallery pictures now come from the shared baseCreator (v0.5.1). MillCreator uses the same code and
  the same 310 pictures, so the two programs look and behave alike.
* With a selection that points at shapes that no longer exist, the control bar no longer shows `0.0 mm × 0.0 mm`.
* The simulator test of a long job no longer fails when grbl-sim ends a few millimetres off the end position.

## v0.1.6

**First run**
* The *Add a device* window has a new order: name, controller, connection (type, port and a blue *Read from device*
  button), units, speed units, work area (X and Y on one line), machine zero, S-value max and laser type.
* An optional camera can be set there, with a *Test* button and the picture rotation.
* *Read from device* now works on the first run (it used to stay on *Reading…*): the button turns grey with *Read OK*
  or red with *Error reading* (in all 30 languages).
* The material field is gone (the device gets the default material), the warnings are black on orange and larger, and
  *Cancel* on the first run quits the program.

**Under the hood**
* The scene, the editor of the work area, the menus, the icons and the generic dialogs (view options, About, quick
  guide, update check, picture dialogs, clipart gallery) moved to the shared baseCreator (v0.3.0), together with the
  new MillCreator app. The `.lcr` file format and the look are unchanged (byte-identical screenshots, a test reads a
  project written by v0.1.5).

## v0.1.5

**Device**
* **Live laser Position:** a switch in the Device tab (off by default, saved with the device, greyed out without a
  connection) that shows the head as a red dot on the work area. Switched on while the machine stands still it homes
  first; during a job, a frame or a jog it only shows the dot, refreshed once a second.
* **Start from:** a device setting, *Home (machine zero)* (the default, as before) or *Current position of the laser*:
  the top-left corner of what is burned is put where the head stands, for the job, the frame and the dry run; the check
  before the job tests the moved design, and the job ends where it started instead of at the machine zero. Exported
  files and the preview keep the design where it is.
* The default jog step is 10 mm (was 5 mm); saved profiles keep their step.

**Look**
* The open-project icon on the tool bar is orange (new project blue, save green).

**Tests and wiki**
* A stuck job in the GRBL simulator tests fails after 20 s and says how many `ok` came and which replies were not a plain
  `ok`, to find the sporadic failure of the long-job test (not reproduced yet).
* The wiki has a page with all keyboard and mouse shortcuts and a page with the GRBL codes (real-time characters,
  `$` commands, the G and M codes the program writes, settings, states, `error:N` and `ALARM:N`), in English and Polish.

## v0.1.4

**Look**
* Ten new colour schemes: a dark and a light one in blue, green, purple, brown and orange (the greys and the accent
  take the colour), named *Dark Blue*, *Light Blue* and so on, in all 30 languages.
* The colour of the workspace around the work area can be chosen in the view options (automatic follows the scheme).
* The new-project icon on the tool bar is blue.

**Web server**
* Every request needs an access phrase (HTTP Basic, default `LightCreator`); it is changed in the program options with
  a Save button and applies at once; it is kept in the settings as base64 (an encoding, not encryption). There is still no encryption.
* A new web page: two columns on a computer (camera on two thirds, control panel and the project on one third), one
  column on a phone (status, camera, project, control); a crossed-out camera when there is none; the project opens
  full screen on double-click with zoom, move and reset; the colour schemes of the program (the one in use by
  default); the camera picture can be rotated, with the device's camera rotation as the default.

**Tests**
* The GRBL simulator tests wait for the `ok` that closes the `$$` report and the `$G` reply instead of an `ok` of an
  earlier line (they failed now and then on the CI).

Claude is named in `CREDITS.md`.

## v0.1.3

**Devices and materials**
* Adding a device is one window with the basic settings (name, controller, laser type, units, **speed units**, work area,
  machine zero, S max, connection) and a first material at the bottom; it opens by itself when there is no device. No
  ready-made profiles and no step-by-step wizard; *More settings…* opens the whole window.
* A device keeps a **library of materials** (at least one): each holds the layer settings. The Layers tab has a header
  to choose, add, rename and delete a material; layers in use are added with default settings, projects bring their
  material along, and the library is saved with the device. New devices come with a few starter materials.
* Cameras: the tick before the name switches a camera on (one at a time, new cameras are ticked), the *Active* field is
  gone; a **Test** button shows the picture before saving; the view mode, zoom and window place are kept per device and
  a working-time clock sits under the picture.

**Layers and G-code**
* Per layer: kerf offset, perforation, tabs / bridges and the **Image** mode with a scan angle (all off by default; the
  G-code of old projects is byte-for-byte the same).
* Snap to objects with guide lines.

**Program**
* **Print…** (Ctrl+P) as a one-page PDF to scale; a **Description** tab saved in the project; the **web server and API**
  (off by default, no password) with a page, status, camera pictures and basic controls.
* The status bar shows the device and the web server; save buttons are green, import buttons blue, delete buttons are
  red with a bin; a Home icon and four diagonal jog buttons; the update window has a Close button and its links work
  (issues #20 to #24).

## v0.1.2

Version numbers now count each part from 0 to 9 (so the last 0.x release will be v0.9.9, then v1.0.0); this release follows v0.0.11 as v0.1.2.

**Devices and safety**
* The device profile is grouped (axes, work area, speeds, G-code, connection, laser heads, rotary, maintenance, zones,
  macros, cameras, notes) in a resizable configuration window with pages; older profiles are read as they are, and
  the G-code of old profiles stays byte-for-byte the same (golden tests).
* Zero in any of four corners, inverted axes and rotated panels, work-area margins, software limits, and a **job check**
  (objects, toolpaths, power, speed, no-go zones, Z range, rotary) that blocks Start, Frame and export on errors.
* After connecting, a GRBL controller is read once; warnings for laser mode off or a different $30. The **Firmware ($$)**
  page shows the settings with their meaning, writes with validation, backs up and restores them.
* Simple streaming mode, a stalled-job report, serial port bound to its USB id, automatic reconnect, and optional
  homing / unlocking after connecting.

**G-code**
* Dialects (GRBL M3 / M4, Marlin, Smoothieware), optional arcs (G2 / G3, off by default), own start / end G-code,
  power mode per layer, maximum speed and acceleration with a ramped time estimate.
* Several laser heads (`T<n>`, S scaled by the head's S max), a focus beam with a big off button, and aiming by a
  red pointer with a dry run.
* Hooks (layer / object start and end) with variables, macros you run by hand, and no-go zones (rectangles and circles,
  optionally with a height range).
* Z axis (range, step per pass) and a rotary attachment (chuck or rollers, Y or a real A axis in degrees).

**Profiles, maintenance and cameras**
* Generic device templates (GRBL diode, GRBL CO2, K40 conversion, Marlin diode), a first-run setup, duplicate, and
  export / import of one profile (format version, strict validation, no port from the file).
* Maintenance: working time and own counters with limits. Per-device notes in Markdown with a preview.
* Several cameras per device with picture settings (brightness, contrast, white balance, noise reduction, YUYV),
  manual lens correction, and alignment of the overlay by 3 or more reference points. RTSP and automatic lens
  calibration are not supported.

**Fixes**
* Pop-up windows, About included, can be made taller again (#19).
* The MIT OR Apache-2.0 licence; a renamed parameter that CodeQL took for a hard-coded cryptographic value.

Nothing in this release has been run against real hardware; see Safety and Limitations.

## v0.0.11

**Materials**
* A material holds the settings of all the layers it needs (mode, speed, power, passes, interval, angle, overscan,
  dithering, minimum power, air assist) together with each layer's colour and label, a category, tags and a note.
* One material serves both laser types, has an id and a translated name; the built-in values can be changed locally
  (double-click to edit) and restored. Libraries: built-in, local main library, and one per device in the new
  **Materials** tab. "Delete all materials" shows the main library again with per-device copies on edit.
* Saved projects carry the device profile, its library and the material used; opening one merges the library with a
  window of differences. Libraries are exported and imported as `.lcb` files with a choice of what goes in.
* Category folding as in the clipart list, category filter, tag suggestions, layer labels picked from a list that you
  can extend, striped name-and-tag lists with scroll arrows, and a draggable border between list and editor.

**Interface**
* Side-panel tabs can be dragged into any order; the side panel no longer widens by itself.
* Questions are asked in the program's own language; pop-up windows share one style and resize both ways.
* Camera view: no more large bottom margin in its own window; the side tab is selected again when it is turned back on.

## v0.0.10

**Languages**
* 23 more European languages, 30 in all: Български, Català, Hrvatski, Čeština, Dansk, Nederlands, Eesti, Français,
  Ελληνικά, Magyar, Íslenska, Gaeilge, Latviešu, Lietuvių, Malti, Norsk bokmål, Português, Română, Slovenčina,
  Slovenščina, Español, Svenska and Українська (Russian is left out). The texts live in `assets/lang/<code>.txt`, one file
  per language, keyed by the line of `assets/lang/keys.txt`.
* They were prepared with machine help; corrections from native speakers are welcome.
* Tests check that every language file is complete, keeps the `{}` placeholders and that the interface font has a glyph
  for every character used.

## v0.0.9

**Backup and updates**
* **Help > Download backup…** saves a zip with your settings (device profiles, language, colour scheme, material
  presets, recent files) and the whole clipart folder.
* **Help > Restore from backup…** reads such a file back (after a confirmation); the start window offers it with a green
  button when no profile files are found.
* The program looks for a newer release on GitHub when it starts (switch off in Settings > Program options…);
  **Help > Check for updates…** does it by hand. A newer version opens the page with the packages.
* The About window has the slim look of the preview and camera windows.

**Release packages**
* macOS: fixed the app bundle metadata. The macOS build of v0.0.8 failed, so v0.0.8 was never published as a release;
  v0.0.9 contains everything of v0.0.8 and builds for all systems.

## v0.0.8

**Editor**
* Click a handle of the selection to swap resizing for turning and slanting: round corner handles rotate (Shift snaps to
  15°), diamond edge handles slant; the frame is red while resizing and blue while turning / slanting.
* **Spiral** tool (I) with a number-of-turns window (3 by default). The polygon and spiral windows have the slim look
  of the preview window, no OK button, stay while the tool is active, sit in the corner of the work area and a change
  in them also applies to the shape drawn last. The polygon has a slider from 5 to 36 sides, the spiral from 1 to 24 turns.

**Saving**
* A "File saved" message for 5 seconds after saving by hand.
* **Auto-save** (Settings > Program options…, every 120 s by default): work without a file name goes to a temporary
  folder, a named file is saved in place.
* Closing with unsaved work asks Save, Discard (deletes the temporary file) or Cancel; the question also appears for the
  window close button and Quit (on macOS Cmd+Q).

**Preview and device**
* Preview: slimmer bottom margin, the real job time at the slider position, ×10 by default, play / pause with icons and a
  fixed width.
* Device tab: jog, cancel jog, home, unlock and the jog options are locked while a job runs; Connect is green,
  Disconnect purple.

**Other**
* `SUPPORT.md` in English (Polish in `SUPPORT.pl.md`).
* macOS: the app bundle is ad-hoc code signed and carries a camera usage description.
* The tool-name test no longer fails in debug builds (CI).

## v0.0.7

**Window and bars**
* Own flat, square window frame with a title bar and minimise / maximise / close buttons (no system frame).
* New control bar: tool name in a fixed-width box, New / Open / Save, grid, secondary grid and snap icons, green / grey
  Toolpaths button, Preview and Camera view buttons that turn light blue while their window is open and close it when
  pressed again, Overlay button after Camera view. START / STOP in capitals; Start and Frame need a connected laser.
* **File > Open recent** with the last 10 files.
* **Arrange bar** between the work area and the side panel: align, centre, turn, mirror, group, lock and order as icons.
  Union, intersection, subtract and exclusive or on the tool bar. Double chevrons show when more icons are out of sight.
* Arrange menu regrouped (curve editing together, "Round corners…" with it; Adjust and Trace image apart), wider menus,
  new icons for node editing and trace image, "Centre on each other".

**Panels**
* Properties laid out as a table with titled sections and icon buttons of one size; Layers tab with the note on top,
  switch headings (output, visible, air pump) and the layer colour in the settings title; image settings only for
  layers that hold bitmaps.
* **Air assist** per layer (M8 / M9 for GRBL, fan commands for Marlin).
* Layer speeds are kept per device: default 1000 mm/min for every layer, saved in the device profile.
* Speed units per device: per second or per minute, millimetres or inches, converted automatically.
* Device tab: jog arrows, Home, Unlock, Pause and Resume as large icon buttons, orange cancel-jog, full-width STOP,
  frame power with the other jog options, properties in full width. Console output has its own background.
* Clipart categories fold up with an arrow on their title line.

**Preview and camera**
* The preview opens zoomed to the objects to burn; fit icons in its title line; slimmer window titles.
* Camera view: zoom in / out, drag, default zoom, icons for floating / separate window / tab, no address shown.
* The Start button turns into STOP while a job runs, and Frame is disabled meanwhile.
* Toolpaths on the work area are drawn in higher contrast.

**Documentation**
* Screenshots moved to their own page (`docs/SCREENSHOTS.md`) and re-rendered; wiki and quick guide updated.
* A test keeps the version in `app.rs`, `Cargo.toml`, `VERSIONS.md` and `SECURITY.md` in sync.

## v0.0.6

**Release packages**
* Releases now also include Linux ARM64 (`.tar.gz`, `.deb`) and macOS Intel (`.dmg`) builds.

## v0.0.5

From this release the tag is `v` plus the version in `Cargo.toml` (`v0.0.5`), as the release workflow requires.

**Clipart gallery**
* Side-panel tab with 310 bundled single-colour pictures in 9 categories, searchable, placed on the active layer
  at a chosen size (multi-part pictures are grouped). Blue dot: shipped with the program; green dot: saved or
  downloaded by you.
* Online search of open icon collections (Iconify) with licence and author shown, saving to your disk under a
  category of your choice, downloading from a web address, adding SVG files; rename, move and delete your pictures.
* Gallery pictures are ordinary shapes and can be edited node by node.

**Navigation**
* Hold Space to pan with any tool. Pan, zoom in and zoom out are a separate group on the tool bar, together
  with "Fit work area" (Ctrl+0) and "Fit all objects" (Ctrl+9); Ctrl++ and Ctrl+- zoom.

**Editing**
* Heart added to the automatic shapes. The tool bar is split into selecting / node editing, insert tools and
  navigation.
* Edit nodes from the Arrange menu, the context menu or by double-clicking a shape; text is no longer converted
  to curves behind your back.
* The node-editing bar hides when another window such as the preview is clicked.

**Project**
* SUPPORT.md and a Buy me a coffee banner; interface icons are collected from `assets/ui-icons` by the build
  script, with a test that every requested icon exists.

## v0.04

**Devices and connections**
* Network (TCP) link, for example to `ser2net` on a Raspberry Pi; on Linux, Laser > Share over network (ser2net)…
  prepares ser2net for a laser plugged into this computer.
* Camera URL per device (MJPEG stream or JPEG snapshot) with a Camera view that floats, opens as a separate
  window or docks as a side tab; picture rotation is a device setting. The camera overlay on the work area can
  be switched on and off at any time.
* "Read from device" and the device configuration window grouped into Device, Connection and Camera.
* New layers start at 100 % power and 1000 mm/s.

**Editing**
* Round corners of shapes, of selected nodes, and between two straight lines.
* Object locking (copies are not locked), crossing selection (right to left touches, left to right wholly inside),
  Escape twice returns to the select tool, flips and rotations in their own section of the context menu.
* Auto-fit of the work area to the window; View options with the work-area background colour (light grey in dark
  schemes, white in light ones) and line thickness; thinner lines.
* Layer names in the colour strip and a layer options window (double-click a layer name).

**Preview**
* The machine zero is shown at its real corner and jobs start and end there.
* Smooth playback in job time with selectable speed; totals (time, length, passes, moves) under the picture.

**Interface**
* All icons and text fonts come from the `assets` folder (SVG icon set, Noto fonts) and are embedded.
* Icons on every menu entry, including the native macOS menu bar.
* Help > Quick guide (F1, English and Polish) and a link to the project page on GitHub.

## v0.03

**Design and editing**
* Bézier node editing (N), text tool (T) with system fonts, boolean operations (union, intersection, subtract,
  exclusive or), shape offset, grouping (layers unchanged), right-click context menu.
* Automatic shapes: triangle, five-pointed star and polygon with 3 to 360 sides.
* Image import dialog (rotate, flip, brightness, contrast, gamma, auto levels, negative, size), adjusting
  images already on the page, and tracing bitmaps into curves.
* Import and export grouped in submenus; Adobe Illustrator / PDF import (PDF-compatible files).
* Grid options: main and finer secondary grid with their own distances and colours.

**Engraving and output**
* Raster image engraving with threshold, Floyd-Steinberg, Jarvis, Stucki, Atkinson, ordered and grayscale modes.
* Offset fill layer mode.
* Layers can be reordered to change the burn order; the layer colour is shown in Properties.
* Preview window: each burn operation in its own colour, travel moves, per-operation switches, play / scrub.
* Material library with built-in starting values and your own presets.
* PLT / DXF export for Ruida and Trocen software.

**Devices**
* A profile now holds controller (GRBL, Marlin, Ruida, Trocen), laser type, units, port, jog settings and the
  camera alignment. The Device tab selects a device and shows its settings.
* Marlin streaming, live serial console tab, "Read from device" in the device configuration window.
* Start window to choose the device; the editor opens only after a profile exists.
* Millimetre or inch units per device.
* Camera overlay with four-corner perspective alignment (live capture with `--features camera`).

**Project**
* The "Cuts / Layers" tab is now "Layers". New SECURITY.md, per-OS INSTALL.md, screenshots in the README.
* Development happens on the `dev` branch; `main` and the version branches only receive releases.

## v0.02

* Native macOS menu bar (via `muda`, as in VectorCraft); Windows and Linux keep an in-window menu bar. Both
  are generated from one menu definition.
* Interface languages: English (default), Polski, Deutsch, Italiano, Suomi, 中文, हिन्दी, switchable at run time.
* Colour schemes: Dark, Light Dark, Medium Light, Light. Language and scheme are remembered.
* Application icon in several sizes, used for the window, Dock, Windows executable, About window and the
  Linux desktop entry.
* Added INSTALL.md, FEATURES.md and this file.

## v0.01

* First release: Rust / egui rewrite of the LightBurn workflow with design tools, SVG import / export,
  G-code generation, cut layers and GRBL laser control.
* About window with version and origin information.
