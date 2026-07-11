# RBX1 Executable Format Draft

Status: **Draft 0.1**. Freeze during S20.

RBX1 is a tiny load-and-jump executable format for early guest programs.

```text
Offset  Size  Meaning
0       4     ASCII "RBX1"
4       2     preferred load address
6       2     entry address
8       2     initialized image size
10      2     BSS size
12      4     flags/reserved
16      ...   program image
```

## Loader behavior

1. validate magic and sizes,
2. verify the image fits permitted memory,
3. copy initialized bytes,
4. zero BSS,
5. establish the initial ABI state,
6. transfer to the entry address,
7. return to the shell through a documented exit call.

Relocation, shared libraries, dynamic linking, and permissions are outside version one.
