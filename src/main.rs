mod openal;
use openal::*;
use std::ptr::{null, null_mut};
use std::ffi::c_void;
use std::time::Duration;
use wavers::*;
use std::thread::sleep;
use std::mem::size_of;

fn main()
{
    unsafe {
        let dev = alcOpenDevice(null());
        let ctx = alcCreateContext(dev, null());

        if alcMakeContextCurrent(ctx) == 0
        {
            println!("Error setting current context!");
            alcDestroyContext(ctx);
            alcCloseDevice(dev);
        }

        let mut wavf: Wav<i16> = Wav::from_path("sound.wav").unwrap();
        let source = wavf.read().unwrap();
        let srclen = source.len();

        let samples: &[i16] = &source.convert();

        let mut al_source: u32 = 0;
        let mut al_sample_set: u32 = 0;

        let fmtch = wavf.get_fmt_chunk();
        let format = match (wavf.n_channels(), fmtch.bits_per_sample) {
            (1, 8) => AL_FORMAT_MONO8,
            (1, 16) => AL_FORMAT_MONO16,
            (2, 8) => AL_FORMAT_STEREO8,
            (2, 16) => AL_FORMAT_STEREO16,
            _ => {
                eprintln!("Unsupported format");
                return;
            }
        };

        alGenSources(1, &mut al_source);
        alGenBuffers(1, &mut al_sample_set);

        alBufferData(
            al_sample_set, 
            format as i32, 
            samples.as_ptr() as *const c_void,
            (srclen * size_of::<i16>()) as i32,
            wavf.sample_rate()
        );

        alSourcei(al_source, AL_BUFFER as i32, al_sample_set as i32);
        
        alSourcei(al_source, AL_LOOPING as i32, 1);

        alSourcePlay(al_source);

        sleep(Duration::from_secs(142));

        alSourceStop(al_source);

        alDeleteSources(1, &al_source);
        alDeleteBuffers(1, &al_sample_set);

        let ctx = alcGetCurrentContext();
        let dev = alcGetContextsDevice(ctx);

        alcMakeContextCurrent(null_mut());
        alcDestroyContext(ctx);
        alcCloseDevice(dev);
    }
}
