🌐 **English** · [Polski](Panele-i-karty) · [简体中文](Panes-and-Tabs-ZH) · [한국어](Panes-and-Tabs-KO)

# Panes and Tabs

How to arrange the work area of LightCreator: a drawing next to its preview, two drawings at once, the preview on a second monitor. Everything here is the same in LightCreator, MillCreator and PenCreator.

```
+--------------------------------------------+------------------+
| drawing A | drawing B | + || Preview | +    | Properties | ... |
|---------------------------||----------------|                  |
|                           ||                |   right panel    |
|          pane 1           ||     pane 2     |  (its own tabs)  |
|                           ||                |                  |
+--------------------------------------------+------------------+
```

## What is a tab

The work area shows **tabs**, in a bar above it:

* every open **drawing** (a dot on the tab means unsaved changes);
* the **Preview**;
* **Preview G-code**: the G-code of a project as text;
* the **Product preview** of a drawing (**View → Product preview…**);
* the **G-code analysis** of a file;
* the **Camera view**, when it is shown as a tab in the work area.

The **+** at the end of a bar makes a new drawing. A tab exists once: opening a project that is open already shows its tab, and a project has one preview, one G-code text and one camera view.

A **pane** is a part of the work area with its own bar of tabs. There are **three panes at most**. With one pane (the start) you see just the one bar.

## Make a second pane

Open at least **two tabs** first: a pane needs a tab of its own, so with one tab nothing happens. Then either:

* **View → Split view: side by side** or **View → Split view: one above the other**: the last tab of the bar goes to a new pane; or
* right-click the tab you want to move and choose **Move to pane 2**.

## Make a third pane

Right-click a tab in a pane with two tabs or more and choose **Move to pane 3**. The **Split view** entries make only the second pane.

## Move a tab

* **Drag the tab** onto the bar of another pane: a line shows where it lands. Or drop it on the body of that pane (the pane gets a frame): the tab goes to the end of its bar.
* Drag it along its own bar to change the order.
* Or use its menu (right click): **Move to pane N**.

Dragging moves a tab only between the panes there are: a new pane comes from the menu.

## Change the sizes and the direction

* **Drag the line between two panes** to change their sizes. A pane does not get smaller than 160 points.
* **Double-click the line** to make the panes equal.
* With two or three panes, **View → Split view: …** changes the direction: side by side or one above the other. The tabs stay where they are.

## Back to one pane

* **View → Single view** puts all the tabs in one pane again.
* Closing the last tab of a pane closes the pane, and the others close up. So does moving its last tab away.
* Closing the last open drawing (after the question about saving it, when it has unsaved work) asks **Close the program?**: **Close the program** closes it, **Back to the start screen** (or Escape) shows the start screen.

## Close a tab

Click its cross, click it with the **middle button**, or choose **Close tab** in its menu (right click). A drawing with unsaved changes asks first.

## Which drawing the tools work on

One drawing is the **active** one: the tools, the menus and the keys work on it. A drawing in another pane is shown for looking only, with a zoom of its own. **Click it, or its tab, to make it the active one.** While the preview, the G-code, the camera or another tab that is only looked at is in front of the pane you used last, the tools on the left, the arrange bar on the right and the colours of the layers are greyed out; a click in a drawing brings them back.

## Product preview

**View → Product preview…** opens a tab that shows the active drawing on a product, for example a T-shirt, a sweatshirt or a hoodie. It needs a plugin of product previews: **Settings → Plugins… → Official plugins** → **T-shirts, bags, mugs and bottles**.

* The left column has the choices of the plugin (garment, size XXS–XXXL, front pocket, zip, front and back or one side, sleeves, hood, sizes), the **Colour of the product** and the **Colour of the objects** (by default black on a light product, white on a dark one).
* The first field of the column chooses the product: **T-shirt or hoodie**, **Bag** (tote, drawstring, paper), **Mug** (classic, large, enamel, espresso) or **Bottle** (thermal, sports, wine, beer). A mug and a bottle also have **Unrolled surface**: the way round them laid flat, for a design that goes round. The objects are not bent round the product.
* **Drag** an object of the drawing where it goes, also onto another piece (front, back, sleeve, hood); a corner resizes it. A click on an object shows its piece, position, scale, size, rotation and colour in the left column: **Real size** gives it the size it has in the drawing, **Centre** puts it in the middle of the piece, and it can have a colour of its own. The wheel zooms, a drag on the background moves the picture, a double click fits it. The buttons in the lower left corner of the picture zoom in, zoom out and show the whole product.
* **Mirror image** (on in a new preview) shows the objects turned over left to right, as a drawing cut mirrored for a heat press comes out on the garment. The objects of a piece are turned over together, so a word made of separate letters still reads. Switch it off for a drawing that is not cut mirrored. In a project whose preview was arranged before this choice existed it is off.
* **Show the print areas** draws the usual print areas; an object that sticks out of its piece is marked.
* Where the objects are is saved with the project (one undo step for each move). The tab belongs to the drawing it was opened for.

## A tab in a window of its own

The **Preview**, the **G-code text** and the **Camera view** can go to a separate window, for example on a second monitor. A drawing cannot.

1. Right-click the tab and choose **Open in a separate window**.
2. Move the window where you want it. It remembers its place and its size.
3. **Back to the main window**, at the top of the window, or closing the window puts the tab back, in the pane it was taken out of.

**View → Single view** does not touch these windows.

## Three ways to work

* **Drawing and preview side by side:** open the preview (**Laser → Preview window…** or the **Preview…** button; Ctrl+Shift+P), then **View → Split view: side by side**. Check that the preview tab is the one that went to pane 2; if not, drag it there. The preview is made when its tab is opened, gone to or clicked, not while you work on the project. With the preview in a pane beside the drawing, a line above the picture says when the project has changed since, and the green **Refresh** at its right end (or a click on the tab) makes it again.
* **Preview…** and **Camera view** on the bar first bring an open view to the front when it is behind another tab, in a pane that is not in use or in a window of its own; pressed when it is in front, they close it.
* **A closed view comes back to its place:** the preview, the G-code, the product preview and the camera view open again in the pane (or the window) they were closed in, also when that pane went away with them, and the pane has its size again. The program remembers this after it is closed too. **View → Single view** forgets it.
* **Two drawings at once:** open both, then **View → Split view: side by side**. Click the one you want to edit: the other stays in view with its own zoom.
* **Preview on a second monitor:** right-click the preview tab, **Open in a separate window**, and drag the window to that monitor.

## The right panel

The panel at the right is separate from the panes. It has its own tabs: **Properties**, **Layers**, **Device**, **Control**, **Console**, **Clipart**, **Description** and **Recording** (a panel for each camera, the photos aside, the long lines), and the camera or a plugin when they ask for one (these two stay at the end of the row).

* **Drag a tab** in its row to change the order. The order is remembered.
* **Drag the left edge** of the panel to change its width.
* The arrow at the start of the row **hides the panel**: the names of the tabs stay on a narrow strip, written vertically. Click a name to open the panel on that tab; the button on the strip (**Show the panel**) opens it again.

Tabs of the right panel and tabs of the work area do not mix: you cannot drag one to the other.

## Remembered

The panes, the tabs in them, the direction and the sizes are saved with the settings of the program and come back when you start it again, without the tabs of what is no longer open. So do the order of the right panel's tabs and whether it is hidden.

See also: [Design Tools](Design-Tools), [Keyboard Shortcuts](Keyboard-Shortcuts), [Menus](Menus).
