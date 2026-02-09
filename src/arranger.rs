use anyhow::Result;
use midly::num::u4;
use midir::{MidiOutput, MidiOutputConnection};
use crate::sequencer::Sequencer;

pub struct Arranger {
    sequencers: Vec<Sequencer>,
    midi_out: MidiOutput,
}

impl Arranger {
    // TODO: Add config file as input.
    pub fn new() -> Result<Self> {
        let seqs = 8;
        let mut sequencers: Vec<Sequencer> = Vec::new();
        let midi_out = MidiOutput::new("m4 MIDI Out")?;

        for n in 0..seqs {
            // TODO: Add bounds check.
            sequencers.push(Sequencer { channel: u4::new(n) });
        }

        Ok(Arranger { sequencers, midi_out })
    }
}
