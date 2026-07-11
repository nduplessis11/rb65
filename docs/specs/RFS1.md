# RFS-1 Filesystem Draft

Status: **Draft 0.1**. Do not treat layout values as frozen before S17.

RFS-1 is a deliberately small FAT-like filesystem over 512-byte sectors.

## Proposed layout

```text
sector 0             boot sector
sector 1             superblock
following sectors    allocation table
next fixed region    root directory
remaining sectors    data clusters
```

## Proposed allocation entries

Each allocation entry is 16 bits:

```text
$0000        free
$0001-$FFF6  next cluster
$FFF7        unusable
$FFF8-$FFFF  end of chain
```

## Proposed 32-byte directory entry

```text
0-15    ASCII filename, zero padded
16      attributes
17      reserved
18-19   first cluster
20-23   byte length
24-27   modification field (format TBD)
28-31   reserved
```

## Version-one feature order

1. format and mount,
2. list root directory,
3. open/read/seek,
4. create/write,
5. delete,
6. consistency checker,
7. subdirectories only after the flat-root implementation is stable.

## Required host tools

Eventually provide format, image inspection, copy-in/copy-out, and fsck tools. These manipulate raw image bytes; they are not guest filesystem shortcuts inside the emulator.
