# 0003. The database is the source, XMP files are the backup

- Status: Accepted by Paolo, 2027-01-02
- Requirements: DAT-1, DAT-5, DAT-7, DAT-8, DEV-4 and DAM-18 in the [MVP specification](../specs/mvp.md)

## Context

Developments and their history need one authoritative place. Photographs also move between programs and disks, so a copy of the development should travel with the file.

## Decision

1. Tank always works from its database. Every change is saved there at once, with permanent history.
2. The XMP beside the photograph is a backup, written only when the user saves.
3. If Tank's fields in the XMP are newer than the database, Tank asks whether to align the database with the file. The previous version stays in the history.
4. Tank uses the existing XMP of darktable or Ansel, with its own fields, and keeps every field it does not know.

## Alternatives

- **The XMP is authoritative and the database is a rebuildable index.** Considered first, then rejected by Paolo: history would not fit, and unsaved work would depend on the XMP.
- **Write the XMP at every change.** Keeps both aligned, but the user loses control over which version is saved.

## Consequences

- The database holds data that exists nowhere else: history and unsaved changes. It is therefore backed up daily and the copy is verified.
- The database cannot be rebuilt completely from XMP files.
- Removing a photograph from the library deletes its development and history at once. Tank warns first if changes are not in the XMP.
- Two programs share one XMP file. Another program may drop Tank's fields, so coexistence must be tested.

## Validation

Interrupt saves at every step and check that the previous version survives. Restore a backup. Edit one photograph in Tank, darktable and Ansel in turn and check that no field is lost. None of this has been tested yet.
