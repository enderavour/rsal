# rsal - Example of wave sound playback using Rust with OpenAL binding

### To start the example, clone the repository:
```cmd
git clone https://github.com/enderavour/rsal.git
```
- Put wave sound file with "sound.wav" filename inside the cloned directory
- perform 
```cmd
cargo run
```
command.

### Additional Info
OpenAL binding was generated using bindgen utility. To correctly compile and link the program,
it may be required to put EFX-Util.lib and OpenAL32.lib static libraries into the project folder.
