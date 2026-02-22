use std::sync::{Arc, Mutex};

use itertools::Itertools;
use rustysynth::{MidiFile, MidiFileSequencer, SoundFont, Synthesizer, SynthesizerSettings};
use tinyaudio::{OutputDevice, OutputDeviceParameters, run_output_device};

const SAMPLE_RATE: i32 = 44100;

#[derive(Default)]
pub struct MidiPlayer {
    midi_file: Arc<Mutex<Option<Arc<MidiFile>>>>,
    sound_font: Arc<Mutex<Option<Arc<SoundFont>>>>,
    sequencer: Arc<Mutex<Option<MidiFileSequencer>>>,

    device: Option<OutputDevice>,
}

impl MidiPlayer {
    pub fn set_midi_file(&mut self, midi_file: &Option<Arc<MidiFile>>) {
        *self.midi_file.lock().unwrap() = midi_file.as_ref().map(|midi| midi.clone());
        if let Some(seq) = &mut *self.sequencer.lock().unwrap() {
            seq.stop();
        }
    }

    pub fn set_sound_font(&mut self, sound_font: &Option<Arc<SoundFont>>) {
        *self.sound_font.lock().unwrap() = sound_font.as_ref().map(|sf| sf.clone());
        self.prepare_sequencer();
    }

    pub fn play(&mut self) {
        let params = OutputDeviceParameters {
            channels_count: 2,
            sample_rate: SAMPLE_RATE as usize,
            channel_sample_count: SAMPLE_RATE as usize / 10,
        };

        let mut left: Vec<f32> = vec![0_f32; params.channel_sample_count];
        let mut right: Vec<f32> = vec![0_f32; params.channel_sample_count];

        if let Some(seq) = &mut *self.sequencer.lock().unwrap()
            && let Some(midi) = &*self.midi_file.lock().unwrap()
        {
            seq.play(&Arc::clone(midi), false);
        }

        let sequencer = Arc::clone(&self.sequencer);
        let device = run_output_device(params, {
            move |data| {
                if let Some(seq) = sequencer.lock().unwrap().as_mut() {
                    seq.render(&mut left[..], &mut right[..]);
                    for (i, value) in left.iter().interleave(right.iter()).enumerate() {
                        data[i] = *value;
                    }
                }
            }
        })
        .unwrap();
        self.device = Some(device);
    }

    pub fn stop(&mut self) {
        if let Some(seq) = self.sequencer.lock().unwrap().as_mut() {
            seq.stop()
        }
        if let Some(dev) = self.device.as_mut() {
            dev.close()
        }
        self.device = None;
        println!("Sequencer stopped.");
    }

    fn prepare_sequencer(&mut self) {
        let synth_settings = SynthesizerSettings::new(SAMPLE_RATE);
        if let Some(sf) = &*self.sound_font.lock().unwrap()
            && let Ok(synth) = Synthesizer::new(&Arc::clone(sf), &synth_settings)
        {
            let sequencer = MidiFileSequencer::new(synth);
            *self.sequencer.lock().unwrap() = Some(sequencer);
        }
    }
}
