# 330 · A press repeats the page's scripts

**2027-01-01 · M4, M5, B06–B09, J01–J03, S01–S04 · Revision 1.93**

[Page scripts](328-page-scripts.md) ended before the first frame, so a menu
button did nothing. Keeping their process alive would put a page's code next
to a person for as long as the page is open, with its memory and its timers.

**Decision.** Nothing stays alive. The worker numbers every element that can
be pressed and marks it in the document that it returns. The renderer repeats
the number under the pointer, as it does for a link. On a press the session
runs the page's scripts again, from the document that the server sent, and
adds the press to the list of earlier ones. Time and chance repeat exactly, so
the page arrives where it was and then answers.

- **No request.** The network child of the page has ended. A script that wants
  another file or an answer from its site gets a failure, as if offline.
- **No new authority.** The number comes from the page, so it means nothing
  outside it. A page that writes the mark itself reaches its own elements.
- **Links stay links.** An element that leads to an address is never marked.
  The browser follows it itself.
- **One at a time.** A second press waits until the first has its answer. A
  press that fails or finds nothing leaves the page as it is and is forgotten.
  After 32 the page stays as it is.
- **Cost.** A press takes one run and one frame. That is 0.1 to 0.5 s for the
  scripts of the measured pages, and the limits of a run hold for all of it.

Check boxes, choices and their labels change without any listener, which is
how Wikipedia opens its menus.

Two faults in the document model came to light. Unknown selectors such as
`:visible` answered no instead of raising an error, so jQuery never used its
own. Rules for readers without scripts also counted for everyone.

Pages that kept the server's document have no marks. Hovering, typing, dragging
and presses that need fresh data do nothing yet.
