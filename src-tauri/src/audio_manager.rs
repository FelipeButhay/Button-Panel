use rodio::{self, OutputStream, OutputStreamBuilder, Sink, Decoder};
use std::io::BufReader;
use std::{path::PathBuf, sync::Mutex};
use std::fs::{File};

#[allow(dead_code, unused)]
pub struct AudioManager {
    stream: OutputStream,
    sink: Mutex<Sink>,
}

#[allow(dead_code, unused)]
impl AudioManager {
    pub fn new() -> Self {
        let stream = OutputStreamBuilder::open_default_stream().unwrap();
        let mixer = stream.mixer();
        let sink = Sink::connect_new(mixer);

        return Self {
            stream,
            sink: Mutex::new(sink),
        };
    }

    pub fn play(&self, path: PathBuf, vol: f32) -> Result<(), String> {
        let file = File::open(&path)
            .map_err(|e| format!("Error abriendo archivo '{path:?}': {e}"))?;
        let reader = BufReader::new(file);
        let source = Decoder::new(reader)
            .map_err(|e| format!("Error decodificando: {e}"))?;

        self.set_volume(vol);

        let s = &*self.sink.lock().unwrap();
        s.append(source);

        return Ok(());
    }

    pub fn stop(&self) {
        let s = &*self.sink.lock().unwrap();
        s.stop();
    }

    pub fn set_volume(&self, vol: f32) {
        let s = &*self.sink.lock().unwrap();
        s.set_volume(vol);
    }
}