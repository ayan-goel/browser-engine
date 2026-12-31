# 320 · Draw Back and Forward from memory

**2026-12-30 · M4, B06–B09, F02 · Revision 1.77**

Every return to an earlier page loaded it again. That was slow, and one
failed connection left a person unable to go back.

Keep the packet of up to six pages that Back or Forward can still reach,
within 48 MiB for each tab. Draw them again in a fresh renderer at the
restored place. Reload and any new visit still ask the server.

**Invariant:** A kept document stays open in the session, and its confirmed
broker receipt vouches for each later raster. The broker child has already
ended. Releasing a page cancels it. Pages with a query or a submitted form,
which history does not record, are released at once, as is a page whose
drawing failed or was still running.

An earlier copy can be out of date, as in other browsers. Painting before the
images arrive would shorten the first load as well, but would put page pixels
beside a live network child. Keep that order and accept the wait.
