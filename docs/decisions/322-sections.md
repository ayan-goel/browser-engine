# 322 · Open and close sections of a page

**2026-12-31 · M4, R02, B06–B09, S03 · Revision 1.79**

Every `details` section was drawn open, because nothing could open a closed
one. Pages use them for menus, so some covered their own content.

Draw a closed section as its first summary alone. Remove the rest from the
tree before the style pass, so it takes no room, asks for no picture and
offers no link. A press on a summary reports the section's place among all of
them. The session adds or removes `open` in its own copy of the markup and
draws again without a request. Old pixels stay until the new frame arrives,
and nothing on them can be pressed.

**Invariant:** The renderer can only name a number. The session finds the tag
itself, outside comments, scripts and other raw text, and keeps the page
within its size limit. A wrong number changes one section of the same page.

Pictures inside a section that was closed at load show their alternative
text, since the broker child has ended by then. Sections that share a `name`
do not close each other. The offline reader still shows every section open.
