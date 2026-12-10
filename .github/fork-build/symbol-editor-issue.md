# Make it easier to adapt imported symbols in the symbol editor

When I prepare and maintain libraries of electrical symbols, I often need to
clean up a drawing imported from a vendor, fit it into view, and adjust its
geometry before adding connection points. Could you consider the following
improvements to the OpenECraft symbol editor?

### 1. Make the canvas use the available space

Let the canvas fill the space between the Library and Properties panes.
Allow either pane to be resized or hidden so users can make more room for the
drawing. Keep library actions accessible at narrow widths. When a symbol is
selected, fit its graphics, labels and connection points to the canvas.
Provide a **Fit** action to restore that view after zooming or panning.

### 2. Keep circular arcs editable

Support a native circular arc in user symbols. A selected arc should let me
edit its centre, radius, start angle and sweep. Saving and reopening the
project or exporting and importing the symbol library should preserve the arc
and its parameters, so I can keep editing it.

### 3. Trim a stroke at its crossings

Add **Trim curve** to the symbol editor. Hovering over a stroke should
highlight the span between the crossings around the pointer. Clicking should
remove that span or keep it, depending on the selected mode. This should work
with lines, unfilled polylines, circles and circular arcs. Trimming a circle
should leave an editable circular arc. The same geometry operation should
also be available in the CLI and through MCP as `trim_symbol_curve`, so it
can be used when preparing a library in batches.

The canvas change is independent. Curve trimming builds on editable arcs.
These earlier prototypes show the intended interaction:
[#461](https://github.com/nilres/OpenECraft/pull/461),
[#463](https://github.com/nilres/OpenECraft/pull/463) and
[#464](https://github.com/nilres/OpenECraft/pull/464).
