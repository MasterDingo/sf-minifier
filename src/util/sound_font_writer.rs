use std::io::{self, Cursor, Seek, Write};

use paste::paste;
use rustysynth::{InstrumentRegion, PresetRegion, SoundFont, SoundFontInfo, SoundFontVersion};

use crate::util::{BinaryWriter, GeneratorType};

macro_rules! store_generator {
    ($writer:ident, $region:ident, $name:ident, $generators_counter:ident, $scale:expr, $default:expr) => {
        paste! {
            let [<$name:lower>] = ($region.[<get_ $name:lower>]() * $scale) as i16;
            if [<$name:lower>] != $default {
                BinaryWriter::write_u16($writer, GeneratorType::$name as u16)?;
                BinaryWriter::write_i16($writer, [<$name:lower>])?;
                $generators_counter += 1;
            }
        }
    };
}

macro_rules! store_generator_i32 {
    ($writer:ident, $region:ident, $name:ident, $generators_counter:ident, $default:expr) => {
        paste! {
            let [<$name:lower>] = $region.[<get_ $name:lower>]() as i16;
            if [<$name:lower>] != $default {
                BinaryWriter::write_u16($writer, GeneratorType::$name as u16)?;
                BinaryWriter::write_i16($writer, [<$name:lower>])?;
                $generators_counter += 1;
            }
        }
    };
}

macro_rules! store_generator_cents {
    ($writer:ident, $region:ident, $name:ident, $generators_counter:ident, $default:expr) => {
        paste! {
            let [<$name:lower>] = Self::hertz_to_cents($region.[<get_ $name:lower>]());
            if [<$name:lower>] != $default {
                BinaryWriter::write_u16($writer, GeneratorType::$name as u16)?;
                BinaryWriter::write_u16($writer, [<$name:lower>] as u16)?;
                $generators_counter += 1;
            }
        }
    };
}

macro_rules! store_generator_cents_mul {
    ($writer:ident, $region:ident, $name:ident, $generators_counter:ident, $default:expr) => {
        paste! {
            let [<$name:lower>] = Self::mul_factor_to_cents($region.[<get_ $name:lower>]());
            if [<$name:lower>] != $default {
                BinaryWriter::write_u16($writer, GeneratorType::$name as u16)?;
                BinaryWriter::write_u16($writer, [<$name:lower>] as u16)?;
                $generators_counter += 1;
            }
        }
    };
}

macro_rules! store_generator_timecents {
    ($writer:ident, $region:ident, $name:ident, $generators_counter:ident, $default:expr) => {
        paste! {
            let [<$name:lower>] = Self::seconds_to_timecents($region.[<get_ $name:lower>]());
            if [<$name:lower>] != $default {
                BinaryWriter::write_u16($writer, GeneratorType::$name as u16)?;
                BinaryWriter::write_u16($writer, [<$name:lower>] as u16)?;
                $generators_counter += 1;
            }
        }
    };
}

pub struct SoundFontWriter;

impl SoundFontWriter {
    fn hertz_to_cents(x: f32) -> i16 {
        ((x / 8.176_f32).log2() * 1200_f32) as i16
    }

    fn mul_factor_to_cents(x: f32) -> i16 {
        (x.log2() * 1200_f32) as i16
    }

    fn seconds_to_timecents(x: f32) -> i16 {
        (x.log2() * 1200_f32) as i16
    }

    pub fn write_soundfont<W: Write + Seek>(
        writer: &mut W,
        sound_font: &SoundFont,
        strip_meta: bool,
    ) -> Result<(), io::Error> {
        Self::write_typed_chunk(writer, "RIFF", "sfbk", |writer| {
            Self::write_sound_font_info(writer, sound_font.get_info(), strip_meta)?;
            Self::write_sound_font_sample_data(writer, sound_font)?;
            Self::write_sound_font_parameters(writer, sound_font)?;

            Ok(())
        })
    }

    fn write_chunk_to<W: Write + Seek, R: Write + Seek>(
        writer: &mut W,
        four_cc: &str,
        data_reciever: &mut R,
        data_writer: impl Fn(&mut W, &mut R) -> Result<(), io::Error>,
    ) -> Result<(), io::Error> {
        BinaryWriter::write_four_cc(writer, four_cc)?;

        let size_pos = BinaryWriter::get_position(writer);
        BinaryWriter::write_u32(writer, 0)?;

        data_writer(writer, data_reciever)?;

        let end_pos = BinaryWriter::get_position(writer);
        BinaryWriter::at_position(writer, size_pos, |writer| {
            BinaryWriter::write_u32(
                writer,
                (end_pos - size_pos - size_of::<u32>() as u64) as u32,
            )
        })?;

        Ok(())
    }

    fn write_chunk<W: Write + Seek>(
        writer: &mut W,
        four_cc: &str,
        data_writer: impl Fn(&mut W) -> Result<(), io::Error>,
    ) -> Result<(), io::Error> {
        BinaryWriter::write_four_cc(writer, four_cc)?;

        let size_pos = BinaryWriter::get_position(writer);
        BinaryWriter::write_u32(writer, 0)?;

        data_writer(writer)?;

        let end_pos = BinaryWriter::get_position(writer);
        BinaryWriter::at_position(writer, size_pos, |writer| {
            BinaryWriter::write_u32(
                writer,
                (end_pos - size_pos - size_of::<u32>() as u64) as u32,
            )
        })?;

        Ok(())
    }

    fn write_typed_chunk<W: Write + Seek>(
        writer: &mut W,
        chunk_type: &str,
        chunk_subtype: &str,
        data_writer: impl Fn(&mut W) -> Result<(), io::Error>,
    ) -> Result<(), io::Error> {
        Self::write_chunk(writer, chunk_type, |writer| {
            BinaryWriter::write_four_cc(writer, chunk_subtype)?;
            data_writer(writer)
        })
    }

    fn write_list<W: Write + Seek>(
        writer: &mut W,
        list_type: &str,
        data_writer: impl Fn(&mut W) -> Result<(), io::Error>,
    ) -> Result<(), io::Error> {
        Self::write_typed_chunk(writer, "LIST", list_type, |writer| data_writer(writer))
    }

    fn write_asciiz<W: Write + Seek>(
        writer: &mut W,
        label: &str,
        data: &str,
    ) -> Result<(), io::Error> {
        Self::write_chunk(writer, label, |writer| {
            BinaryWriter::write_fixed_length_string(writer, data.len() + 1, data)
        })
    }

    fn write_pgen<W: Write + Seek>(
        writer: &mut W,
        region: &PresetRegion,
    ) -> Result<u16, io::Error> {
        let mut generators_counter = 0_u16;

        if (region.get_key_range_start() << 8 | region.get_key_range_end()) & 0xFFFF != 0x7FFF {
            BinaryWriter::write_u8(writer, (region.get_key_range_start() & 0xFF) as u8)?;
            BinaryWriter::write_u8(writer, (region.get_key_range_end() & 0xFF) as u8)?;
            generators_counter += 1;
        }

        if (region.get_velocity_range_start() << 8 | region.get_velocity_range_end()) & 0xFFFF
            != 0x7FFF
        {
            BinaryWriter::write_u8(writer, (region.get_velocity_range_start() & 0xFF) as u8)?;
            BinaryWriter::write_u8(writer, (region.get_velocity_range_end() & 0xFF) as u8)?;
            generators_counter += 1;
        }

        store_generator_i32!(
            writer,
            region,
            MODULATION_LFO_TO_PITCH,
            generators_counter,
            0
        );
        store_generator_i32!(writer, region, VIBRATO_LFO_TO_PITCH, generators_counter, 0);
        store_generator_i32!(
            writer,
            region,
            MODULATION_ENVELOPE_TO_PITCH,
            generators_counter,
            0
        );
        store_generator_cents_mul!(
            writer,
            region,
            INITIAL_FILTER_CUTOFF_FREQUENCY,
            generators_counter,
            0
        );
        store_generator!(
            writer,
            region,
            INITIAL_FILTER_Q,
            generators_counter,
            10.0,
            0
        );
        store_generator!(
            writer,
            region,
            MODULATION_LFO_TO_FILTER_CUTOFF_FREQUENCY,
            generators_counter,
            1,
            0
        );
        store_generator!(
            writer,
            region,
            MODULATION_ENVELOPE_TO_FILTER_CUTOFF_FREQUENCY,
            generators_counter,
            1,
            0
        );

        store_generator_i32!(
            writer,
            region,
            MODULATION_LFO_TO_VOLUME,
            generators_counter,
            0
        );
        store_generator!(
            writer,
            region,
            CHORUS_EFFECTS_SEND,
            generators_counter,
            10.0,
            0
        );
        store_generator!(
            writer,
            region,
            REVERB_EFFECTS_SEND,
            generators_counter,
            10.0,
            0
        );
        store_generator!(writer, region, PAN, generators_counter, 10.0, 0);
        store_generator_cents_mul!(writer, region, DELAY_MODULATION_LFO, generators_counter, 0);
        store_generator_cents_mul!(
            writer,
            region,
            FREQUENCY_MODULATION_LFO,
            generators_counter,
            0
        );
        store_generator_cents_mul!(writer, region, DELAY_VIBRATO_LFO, generators_counter, 0);
        store_generator_cents_mul!(writer, region, FREQUENCY_VIBRATO_LFO, generators_counter, 0);
        store_generator_cents_mul!(
            writer,
            region,
            DELAY_MODULATION_ENVELOPE,
            generators_counter,
            0
        );
        store_generator_cents_mul!(
            writer,
            region,
            ATTACK_MODULATION_ENVELOPE,
            generators_counter,
            -12000
        );
        store_generator_cents_mul!(
            writer,
            region,
            HOLD_MODULATION_ENVELOPE,
            generators_counter,
            -12000
        );
        store_generator_cents_mul!(
            writer,
            region,
            DECAY_MODULATION_ENVELOPE,
            generators_counter,
            -12000
        );
        store_generator!(
            writer,
            region,
            SUSTAIN_MODULATION_ENVELOPE,
            generators_counter,
            10.0,
            0
        );
        store_generator_cents_mul!(
            writer,
            region,
            RELEASE_MODULATION_ENVELOPE,
            generators_counter,
            -12000
        );
        store_generator!(
            writer,
            region,
            KEY_NUMBER_TO_MODULATION_ENVELOPE_HOLD,
            generators_counter,
            1,
            0
        );
        store_generator!(
            writer,
            region,
            KEY_NUMBER_TO_MODULATION_ENVELOPE_DECAY,
            generators_counter,
            1,
            0
        );
        store_generator_cents_mul!(
            writer,
            region,
            DELAY_VOLUME_ENVELOPE,
            generators_counter,
            -12000
        );
        store_generator_cents_mul!(
            writer,
            region,
            ATTACK_VOLUME_ENVELOPE,
            generators_counter,
            -12000
        );
        store_generator_cents_mul!(
            writer,
            region,
            HOLD_VOLUME_ENVELOPE,
            generators_counter,
            -12000
        );
        store_generator_cents_mul!(
            writer,
            region,
            DECAY_VOLUME_ENVELOPE,
            generators_counter,
            -12000
        );
        store_generator!(
            writer,
            region,
            SUSTAIN_VOLUME_ENVELOPE,
            generators_counter,
            10.0,
            0
        );
        store_generator_cents_mul!(
            writer,
            region,
            RELEASE_VOLUME_ENVELOPE,
            generators_counter,
            -12000
        );
        store_generator_i32!(
            writer,
            region,
            KEY_NUMBER_TO_VOLUME_ENVELOPE_HOLD,
            generators_counter,
            0
        );
        store_generator_i32!(
            writer,
            region,
            KEY_NUMBER_TO_VOLUME_ENVELOPE_DECAY,
            generators_counter,
            0
        );
        store_generator!(
            writer,
            region,
            INITIAL_ATTENUATION,
            generators_counter,
            10.0,
            0
        );
        store_generator_i32!(writer, region, COARSE_TUNE, generators_counter, 0);
        store_generator_i32!(writer, region, FINE_TUNE, generators_counter, 0);
        store_generator_i32!(writer, region, SCALE_TUNING, generators_counter, 100);

        BinaryWriter::write_u16(writer, GeneratorType::INSTRUMENT as u16)?;
        BinaryWriter::write_u16(writer, region.get_instrument_id() as u16)?;

        generators_counter += 1;

        Ok(generators_counter)
    }

    fn write_igen<W: Write + Seek>(
        writer: &mut W,
        region: &InstrumentRegion,
        sound_font: &SoundFont,
    ) -> Result<u16, io::Error> {
        let mut generators_counter = 0_u16;

        store_generator_i32!(
            writer,
            region,
            MODULATION_LFO_TO_PITCH,
            generators_counter,
            0
        );
        store_generator_i32!(writer, region, VIBRATO_LFO_TO_PITCH, generators_counter, 0);
        store_generator_i32!(
            writer,
            region,
            MODULATION_ENVELOPE_TO_PITCH,
            generators_counter,
            0
        );
        store_generator_cents!(
            writer,
            region,
            INITIAL_FILTER_CUTOFF_FREQUENCY,
            generators_counter,
            13500
        );
        store_generator!(
            writer,
            region,
            INITIAL_FILTER_Q,
            generators_counter,
            10.0,
            0
        );
        store_generator_i32!(
            writer,
            region,
            MODULATION_LFO_TO_FILTER_CUTOFF_FREQUENCY,
            generators_counter,
            0
        );
        store_generator!(
            writer,
            region,
            MODULATION_ENVELOPE_TO_FILTER_CUTOFF_FREQUENCY,
            generators_counter,
            1,
            0
        );

        let start_address_offset = region.get_start_address_offset();
        if start_address_offset != 0 {
            let coarse_offset = start_address_offset / 32768;
            let fine_offset = start_address_offset - coarse_offset * 32768;

            BinaryWriter::write_u16(writer, GeneratorType::START_ADDRESS_COARSE_OFFSET as u16)?;
            BinaryWriter::write_i16(writer, coarse_offset as i16)?;

            generators_counter += 1;

            BinaryWriter::write_u16(writer, GeneratorType::START_ADDRESS_OFFSET as u16)?;
            BinaryWriter::write_i16(writer, fine_offset as i16)?;

            generators_counter += 1;
        }

        let end_address_offset = region.get_end_address_offset();
        if end_address_offset != 0 {
            let coarse_offset = end_address_offset / 32768;
            let fine_offset = end_address_offset - coarse_offset * 32768;

            if coarse_offset != 0 {
                BinaryWriter::write_u16(writer, GeneratorType::END_ADDRESS_COARSE_OFFSET as u16)?;
                BinaryWriter::write_i16(writer, coarse_offset as i16)?;
                generators_counter += 1;
            }

            if fine_offset != 0 {
                BinaryWriter::write_u16(writer, GeneratorType::END_ADDRESS_OFFSET as u16)?;
                BinaryWriter::write_i16(writer, fine_offset as i16)?;
                generators_counter += 1;
            }
        }
        store_generator!(
            writer,
            region,
            MODULATION_LFO_TO_VOLUME,
            generators_counter,
            10.0,
            0
        );
        store_generator!(
            writer,
            region,
            CHORUS_EFFECTS_SEND,
            generators_counter,
            10.0,
            0
        );
        store_generator!(
            writer,
            region,
            REVERB_EFFECTS_SEND,
            generators_counter,
            10.0,
            0
        );
        store_generator!(writer, region, PAN, generators_counter, 10.0, 0);
        store_generator_timecents!(
            writer,
            region,
            DELAY_MODULATION_LFO,
            generators_counter,
            -12000
        );
        store_generator_cents!(
            writer,
            region,
            FREQUENCY_MODULATION_LFO,
            generators_counter,
            0
        );
        store_generator_timecents!(
            writer,
            region,
            DELAY_VIBRATO_LFO,
            generators_counter,
            -12000
        );
        store_generator_cents!(writer, region, FREQUENCY_VIBRATO_LFO, generators_counter, 0);
        store_generator_timecents!(
            writer,
            region,
            DELAY_MODULATION_ENVELOPE,
            generators_counter,
            -12000
        );
        store_generator_timecents!(
            writer,
            region,
            ATTACK_MODULATION_ENVELOPE,
            generators_counter,
            -12000
        );
        store_generator_timecents!(
            writer,
            region,
            HOLD_MODULATION_ENVELOPE,
            generators_counter,
            -12000
        );
        store_generator_timecents!(
            writer,
            region,
            DECAY_MODULATION_ENVELOPE,
            generators_counter,
            0
        );
        store_generator!(
            writer,
            region,
            SUSTAIN_MODULATION_ENVELOPE,
            generators_counter,
            10.0,
            0
        );
        store_generator_timecents!(
            writer,
            region,
            RELEASE_MODULATION_ENVELOPE,
            generators_counter,
            0
        );
        store_generator_i32!(
            writer,
            region,
            KEY_NUMBER_TO_MODULATION_ENVELOPE_HOLD,
            generators_counter,
            0
        );
        store_generator_i32!(
            writer,
            region,
            KEY_NUMBER_TO_MODULATION_ENVELOPE_DECAY,
            generators_counter,
            0
        );
        store_generator_timecents!(writer, region, DELAY_VOLUME_ENVELOPE, generators_counter, 0);
        store_generator_timecents!(
            writer,
            region,
            ATTACK_VOLUME_ENVELOPE,
            generators_counter,
            0
        );
        store_generator_timecents!(writer, region, HOLD_VOLUME_ENVELOPE, generators_counter, 0);
        store_generator_timecents!(writer, region, DECAY_VOLUME_ENVELOPE, generators_counter, 0);
        store_generator!(
            writer,
            region,
            SUSTAIN_VOLUME_ENVELOPE,
            generators_counter,
            10.0,
            0
        );
        store_generator_timecents!(
            writer,
            region,
            RELEASE_VOLUME_ENVELOPE,
            generators_counter,
            0
        );
        store_generator_i32!(
            writer,
            region,
            KEY_NUMBER_TO_VOLUME_ENVELOPE_HOLD,
            generators_counter,
            0
        );
        store_generator_i32!(
            writer,
            region,
            KEY_NUMBER_TO_VOLUME_ENVELOPE_DECAY,
            generators_counter,
            0
        );
        store_generator!(
            writer,
            region,
            INITIAL_ATTENUATION,
            generators_counter,
            10.0,
            0
        );
        store_generator_i32!(writer, region, COARSE_TUNE, generators_counter, 0);

        let fine_tune = region.get_fine_tune()
            - sound_font.get_sample_headers()[region.get_sample_id()].get_pitch_correction();
        if fine_tune > 0 {
            BinaryWriter::write_u16(writer, GeneratorType::FINE_TUNE as u16)?;
            BinaryWriter::write_i32(writer, fine_tune)?;
            generators_counter += 1;
        }
        store_generator_i32!(writer, region, SCALE_TUNING, generators_counter, 0);
        BinaryWriter::write_u16(writer, GeneratorType::SAMPLE_ID as u16)?;
        BinaryWriter::write_u16(writer, region.get_sample_id() as u16)?;

        generators_counter += 1;

        Ok(generators_counter)
    }

    fn write_sound_font_info<W: Write + Seek>(
        writer: &mut W,
        sf_info: &SoundFontInfo,
        strip_meta: bool,
    ) -> Result<(), io::Error> {
        Self::write_list(writer, "INFO", |writer| {
            if !strip_meta {
                Self::write_sound_font_version(writer, "ifil", sf_info.get_version())?;
                Self::write_asciiz(writer, "isgn", sf_info.get_target_sound_engine())?;
                Self::write_asciiz(writer, "INAM", sf_info.get_bank_name())?;

                Self::write_asciiz(writer, "irom", sf_info.get_rom_name())?;
                Self::write_sound_font_version(writer, "iver", sf_info.get_rom_version())?;

                Self::write_asciiz(writer, "ICRD", sf_info.get_creation_date())?;
                Self::write_asciiz(writer, "IENG", sf_info.get_author())?;
                Self::write_asciiz(writer, "IPRD", sf_info.get_target_product())?;
                Self::write_asciiz(writer, "ICOP", sf_info.get_copyright())?;
                Self::write_asciiz(writer, "ICMT", sf_info.get_comments())?;
                Self::write_asciiz(
                    writer,
                    "ISFT",
                    &format!("{}:SfMinimizer", sf_info.get_tools()),
                )?;
            }

            Ok(())
        })
    }

    fn write_sound_font_version<W: Write + Seek>(
        writer: &mut W,
        four_cc: &str,
        sf_version: &SoundFontVersion,
    ) -> Result<(), io::Error> {
        BinaryWriter::write_four_cc(writer, four_cc)?;

        BinaryWriter::write_i32(writer, sf_version.get_major())?;
        BinaryWriter::write_i32(writer, sf_version.get_minor())?;

        Ok(())
    }

    fn write_sound_font_sample_data<W: Write + Seek>(
        writer: &mut W,
        sound_font: &SoundFont,
    ) -> Result<(), io::Error> {
        Self::write_list(writer, "sdta", |writer| {
            Self::write_chunk(writer, "smpl", |writer| {
                BinaryWriter::write_wave_data(writer, sound_font.get_wave_data())
            })
        })
    }

    fn write_sound_font_parameters<W: Write + Seek>(
        writer: &mut W,
        sound_font: &SoundFont,
    ) -> Result<(), io::Error> {
        Self::write_list(writer, "pdta", |writer| {
            // PresetInfo
            Self::write_chunk(writer, "phdr", |writer| {
                let mut zone_idx = 0_usize;
                for preset in sound_font.get_presets() {
                    BinaryWriter::write_fixed_length_string(writer, 20, preset.get_name())?;
                    BinaryWriter::write_u16(writer, preset.get_patch_number() as u16)?;
                    BinaryWriter::write_u16(writer, preset.get_bank_number() as u16)?;

                    // !!! TODO
                    // BinaryWriter::write_u16(writer, preset.get_zone_start_index() as u16);
                    BinaryWriter::write_i32(writer, zone_idx as i32)?;
                    zone_idx += preset.get_regions().len();

                    BinaryWriter::write_i32(writer, preset.get_library())?;
                    BinaryWriter::write_i32(writer, preset.get_genre())?;
                    BinaryWriter::write_i32(writer, preset.get_morphology())?;
                }

                // Write last unused preset
                BinaryWriter::write_fixed_length_string(writer, 20, "")?;
                BinaryWriter::write_u16(writer, 0)?;
                BinaryWriter::write_u16(writer, 0)?;

                BinaryWriter::write_i32(writer, zone_idx as i32)?;

                BinaryWriter::write_i32(writer, 0)?;
                BinaryWriter::write_i32(writer, 0)?;
                BinaryWriter::write_i32(writer, 0)?;

                Ok(())
            })?;

            // Preset zone info
            let mut pgen_writer = Cursor::new(Vec::<u8>::new());
            Self::write_chunk_to(writer, "pbag", &mut pgen_writer, |writer, cursor_writer| {
                let mut gen_idx = 0_u16; // Including fake global zone
                // !!! TODO
                for preset in sound_font.get_presets() {
                    for region in preset.get_regions() {
                        BinaryWriter::write_u16(writer, gen_idx)?;
                        BinaryWriter::write_u16(writer, 0)?;

                        let gen_count = Self::write_pgen(cursor_writer, region)?;

                        gen_idx += gen_count;

                        if (region.get_key_range_start() << 8 | region.get_key_range_end()) & 0xFFFF
                            != 0x7FFF
                        {
                            gen_idx += 1;
                        }

                        if (region.get_velocity_range_start() << 8
                            | region.get_velocity_range_end())
                            & 0xFFFF
                            != 0x7FFF
                        {
                            gen_idx += 1;
                        }
                    }
                }

                // Terminal preset
                BinaryWriter::write_u16(writer, gen_idx)?;
                BinaryWriter::write_u16(writer, 0)?;

                Ok(())
            })?;

            // Preset modulators
            // !!! Is it really needed?
            // Self::write_chunk(writer, "pmod", |writer| {
            //    BinaryWriter::write_u32(writer, 0);
            // });

            // Preset Generators
            Self::write_chunk(writer, "pgen", |writer| {
                writer.write_all(pgen_writer.get_ref())?;

                Ok(())
            })?;

            // Instrument info
            Self::write_chunk(writer, "inst", |writer| {
                let mut idx = 0_u16;
                for instrument in sound_font.get_instruments() {
                    BinaryWriter::write_fixed_length_string(writer, 20, instrument.get_name())?;
                    // !!! TODO
                    //BinaryWriter::write_u16(writer, instrument.get_zone_start_index() as u16);
                    BinaryWriter::write_u16(writer, idx)?;
                    idx += instrument.get_regions().len() as u16;
                }
                // The terminal instrument
                BinaryWriter::write_fixed_length_string(writer, 20, "EOI")?;
                BinaryWriter::write_u16(writer, idx)?;

                Ok(())
            })?;

            // Instrument zone info
            let mut igen_writer = Cursor::new(Vec::<u8>::new());
            Self::write_chunk_to(writer, "ibag", &mut igen_writer, |writer, cursor_writer| {
                // !!! TODO
                let mut start_idx = 0_u16; // With the fake global zone
                for instrument in sound_font.get_instruments() {
                    for region in instrument.get_regions() {
                        BinaryWriter::write_u16(writer, start_idx)?;
                        BinaryWriter::write_u16(writer, 0)?;

                        let gen_count = Self::write_igen(cursor_writer, region, sound_font)?;
                        start_idx += gen_count;
                    }

                    // Terminator
                    BinaryWriter::write_u16(writer, start_idx)?;
                    BinaryWriter::write_u16(writer, 0)?;
                    start_idx += 1;
                }

                Ok(())
            })?;

            // Instrument modulators
            // !!! Is it really needed?
            // Self::write_chunk(writer, "imod", |writer| {
            //    BinaryWriter::write_u32(writer, 0);
            //});

            // Instrument generators
            Self::write_chunk(writer, "igen", |writer| {
                writer.write_all(igen_writer.get_ref())?;

                Ok(())
            })?;

            // Sample headers
            Self::write_chunk(writer, "shdr", |writer| {
                for sheader in sound_font.get_sample_headers() {
                    BinaryWriter::write_fixed_length_string(writer, 20, sheader.get_name())?;
                    BinaryWriter::write_i32(writer, sheader.get_start())?;
                    BinaryWriter::write_i32(writer, sheader.get_end())?;
                    BinaryWriter::write_i32(writer, sheader.get_start_loop())?;
                    BinaryWriter::write_i32(writer, sheader.get_end_loop())?;
                    BinaryWriter::write_i32(writer, sheader.get_start())?;
                    BinaryWriter::write_i32(writer, sheader.get_sample_rate())?;
                    BinaryWriter::write_i32(writer, sheader.get_start())?;
                    BinaryWriter::write_u8(writer, sheader.get_original_pitch() as u8)?;
                    BinaryWriter::write_i8(writer, sheader.get_pitch_correction() as i8)?;
                    BinaryWriter::write_u16(writer, sheader.get_link() as u16)?;
                    BinaryWriter::write_u16(writer, sheader.get_sample_type() as u16)?;
                }

                Ok(())
            })?;

            Ok(())
        })
    }
}
