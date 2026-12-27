# aerugoOS
an Operating System built in Rust


# Commands

to build ->
```
cargo bootimage
```

to run ->
```
qemu-system-x86_64 -drive format=raw,file=target/x86_64-aerugo_os/debug/bootimage-aerugo_os.bin

```