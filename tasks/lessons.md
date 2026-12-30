# Lessons

- **If a style reference can be read two ways, clarify first.** "Sidebar icons in the album card style" was understood as colored square thumbnails like a cover; what was wanted was colored icons with no background. In such a case either ask, or show the simplest variant (color only first, without adding a background).

- **In cpui, nested circles lose symmetry** (radio, slider): each edge is rounded to a physical pixel separately. Sizes and inner padding must be a whole number of physical pixels (`view/widgets.rs`); do the visual check with a zoomed image at 100% and 125%.

- **Show a mockup before coding new UI.** The right panel was built from identical gray cards stacked on top of each other and bordered buttons, and was judged "ugly". Avoid a pile of boxes and buttons of equal weight; give priority to the main content (lyrics), remove repeated information.
- **Test global shortcuts also after clicking the list with the mouse:** a focused cpui table captures ↑/↓ even together with Ctrl; injection tests passed without focus.

- "Full rounded" button = full circle (width = height), not a capsule.
- Sidebar active item: do not use a primary-colored background; a light neutral background + colored icon (inactive icons neutral).
- "Apply the design": do not stop at the theme and shared parts. Before saying it is done, put EVERY mockup board side by side with the same page of the application and fix the differences; a list of "differences" does not count the work as done.
