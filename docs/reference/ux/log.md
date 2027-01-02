# Log

Append-only record of changes to this wiki, newest last. Format: `## [date] operation | subject`, where the operation is `ingest`, `query`, `lint` or `decision`.

## [2027-01-01] ingest | First version

Created the wiki from the sources listed in [sources](sources.md): the GNOME HIG read from its source repository, libadwaita and GTK source, studies on photo management and creative software, WCAG 2.2, NN/g articles, the MCP specification, and the manuals of darktable, Lightroom Classic, Capture One and Krita.

Known gaps:

- ISO 3664 and ISO 12646 not read.
- No user research with Tank's own audience; studies on photo management date from 2002 to 2007.
- Monitor colour management on GNOME not verified by experiment.
- Map, Print and Tethering only sketched.
- No rule has been tested in Tank, because there is no interface yet.

## [2027-01-02] decision | The HIG binds only with libadwaita

Paolo decided that, if a toolkit other than libadwaita is chosen, the GNOME HIG is no longer a constraint. The index now explains how to read `hig` rules in each case, and the GNOME pages, the conflict table and the checklist carry the condition. Accessibility targets do not depend on the toolkit, which is still open.
