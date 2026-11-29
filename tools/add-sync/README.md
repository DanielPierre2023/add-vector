# Upstream sync

`UPSTREAM_COMMIT` is the commit of storytold/vectorcraft that ADD Vector was last taken from. The
weekly sync reads it, renames the newer upstream changes the same way (VectorCraft -> ADD Vector,
`vectorcraft` -> `add-vector`, `ai.storyteller.vectorcraft` -> `com.addindividualsolutions.add-vector`,
storytold/vectorcraft -> DanielPierre2023/add-vector) and merges them, then moves it forward.

The native document format keeps its upstream name: ADD Vector reads and writes `.vectorcraft`
files (`"format": "vectorcraft"`), the format craft-libs' `craft-vectorcraft-format` defines.
