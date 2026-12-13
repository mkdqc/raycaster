# Raycaster

A very simple raycaster written in Rust with SDL3. It accepts .ppm p3 files as levels. The pixels of the image are interpreted as follow.

![raycast](images/preview.png)

Black  (0, 0, 0) - Air
Red    (1, 0, 0) - Red wall
Green  (0, 1, 0) - Green wall
Blue   (0, 0, 1) - Blue wall
Goal   (0, 1, 1) - Cyan block with no collisions
Yellow (1, 1, 0) - Yellow block with no collisions that sets the spawn point.

```
cargo run <level filepath>
```

A maze level is included.
```
cargo run levels/abraham.dat
```

There is no way to set the spawn camera orientation of the player from the level file.
There is no limit to the size of levels, but there is also no optimization and as such, very open spaces will slow down the program tremendously.

This is in no way optimized.
