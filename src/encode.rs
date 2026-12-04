//! Streaming encoders for the response formats of OpenAI's speech API. Each one takes mono f32
//! samples as the model decodes them and returns the bytes that can be sent right away, so audio
//! reaches the client while the rest is generated.

use anyhow::{Context, Result, bail};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Mp3,
    Opus,
    Aac,
    Flac,
    Wav,
    Pcm,
}

impl Format {
    pub fn parse(name: &str) -> Option<Self> {
        Some(match name.to_ascii_lowercase().as_str() {
            "mp3" => Self::Mp3,
            "opus" => Self::Opus,
            "aac" => Self::Aac,
            "flac" => Self::Flac,
            "wav" => Self::Wav,
            "pcm" => Self::Pcm,
            _ => return None,
        })
    }

    pub fn content_type(self) -> &'static str {
        match self {
            Self::Mp3 => "audio/mpeg",
            Self::Opus => "audio/ogg; codecs=opus",
            Self::Aac => "audio/aac",
            Self::Flac => "audio/flac",
            Self::Wav => "audio/wav",
            Self::Pcm => "audio/pcm",
        }
    }

    #[cfg(test)]
    pub fn extension(self) -> &'static str {
        match self {
            Self::Mp3 => "mp3",
            Self::Opus => "opus",
            Self::Aac => "aac",
            Self::Flac => "flac",
            Self::Wav => "wav",
            Self::Pcm => "pcm",
        }
    }

    pub fn is_supported(self) -> bool {
        self != Self::Aac
    }
}

pub trait AudioEncoder: Send {
    fn push(&mut self, pcm: &[f32]) -> Result<Vec<u8>>;
    fn finish(&mut self) -> Result<Vec<u8>>;
}

pub fn encoder(format: Format, sample_rate: u32) -> Result<Box<dyn AudioEncoder>> {
    Ok(match format {
        Format::Pcm => Box::new(Pcm),
        Format::Wav => Box::new(Wav {
            sample_rate,
            header_sent: false,
        }),
        Format::Mp3 => Box::new(Mp3::new(sample_rate)?),
        Format::Opus => Box::new(OggOpus::new(sample_rate)?),
        Format::Flac => Box::new(Flac::new(sample_rate)?),
        Format::Aac => bail!("aac is not supported, use mp3, opus, flac, wav or pcm"),
    })
}

fn to_i16(sample: f32) -> i16 {
    (sample.clamp(-1.0, 1.0) * 32767.0).round() as i16
}

fn pcm16_bytes(pcm: &[f32]) -> Vec<u8> {
    pcm.iter().flat_map(|&s| to_i16(s).to_le_bytes()).collect()
}

/// Raw 16-bit little-endian mono samples, as OpenAI's `pcm`.
struct Pcm;

impl AudioEncoder for Pcm {
    fn push(&mut self, pcm: &[f32]) -> Result<Vec<u8>> {
        Ok(pcm16_bytes(pcm))
    }

    fn finish(&mut self) -> Result<Vec<u8>> {
        Ok(Vec::new())
    }
}

/// A WAV whose length is unknown when its header is sent: the RIFF and data sizes are
/// `0xFFFFFFFF`, as OpenAI's streamed WAVs have them, which players read as "until the end".
struct Wav {
    sample_rate: u32,
    header_sent: bool,
}

pub fn wav_header(sample_rate: u32, data_len: u32) -> Vec<u8> {
    let riff_len = if data_len == u32::MAX {
        u32::MAX
    } else {
        data_len + 36
    };
    let mut h = Vec::with_capacity(44);
    h.extend_from_slice(b"RIFF");
    h.extend_from_slice(&riff_len.to_le_bytes());
    h.extend_from_slice(b"WAVEfmt ");
    h.extend_from_slice(&16u32.to_le_bytes());
    h.extend_from_slice(&1u16.to_le_bytes());
    h.extend_from_slice(&1u16.to_le_bytes());
    h.extend_from_slice(&sample_rate.to_le_bytes());
    h.extend_from_slice(&(sample_rate * 2).to_le_bytes());
    h.extend_from_slice(&2u16.to_le_bytes());
    h.extend_from_slice(&16u16.to_le_bytes());
    h.extend_from_slice(b"data");
    h.extend_from_slice(&data_len.to_le_bytes());
    h
}

impl AudioEncoder for Wav {
    fn push(&mut self, pcm: &[f32]) -> Result<Vec<u8>> {
        let mut out = Vec::new();
        if !self.header_sent {
            out = wav_header(self.sample_rate, u32::MAX);
            self.header_sent = true;
        }
        out.extend(pcm16_bytes(pcm));
        Ok(out)
    }

    fn finish(&mut self) -> Result<Vec<u8>> {
        self.push(&[])
    }
}

struct Mp3 {
    encoder: mp3lame_encoder::Encoder,
}

impl Mp3 {
    fn new(sample_rate: u32) -> Result<Self> {
        use mp3lame_encoder::{Bitrate, Builder, Mode, Quality};
        let mut builder = Builder::new().context("cannot create the MP3 encoder")?;
        let e = |e: mp3lame_encoder::BuildError| anyhow::anyhow!("MP3 encoder: {e:?}");
        builder.set_num_channels(1).map_err(e)?;
        builder.set_sample_rate(sample_rate).map_err(e)?;
        builder.set_mode(Mode::Mono).map_err(e)?;
        builder.set_brate(Bitrate::Kbps64).map_err(e)?;
        builder.set_quality(Quality::Good).map_err(e)?;
        builder.set_to_write_vbr_tag(false).map_err(e)?;
        Ok(Self {
            encoder: builder.build().map_err(e)?,
        })
    }
}

impl AudioEncoder for Mp3 {
    fn push(&mut self, pcm: &[f32]) -> Result<Vec<u8>> {
        let mut out = Vec::with_capacity(mp3lame_encoder::max_required_buffer_size(pcm.len()));
        let clamped: Vec<f32> = pcm.iter().map(|s| s.clamp(-1.0, 1.0)).collect();
        self.encoder
            .encode_to_vec(mp3lame_encoder::MonoPcm(&clamped[..]), &mut out)
            .map_err(|e| anyhow::anyhow!("MP3 encoder: {e:?}"))?;
        Ok(out)
    }

    fn finish(&mut self) -> Result<Vec<u8>> {
        let mut out = Vec::with_capacity(7200);
        self.encoder
            .flush_to_vec::<mp3lame_encoder::FlushNoGap>(&mut out)
            .map_err(|e| anyhow::anyhow!("MP3 encoder: {e:?}"))?;
        Ok(out)
    }
}

/// Opus in an Ogg container (RFC 7845), 20 ms packets, one page per push so each reaches the
/// client at once.
struct OggOpus {
    encoder: opus::Encoder,
    writer: ogg::PacketWriter<'static, Vec<u8>>,
    pending: Vec<f32>,
    frame: usize,
    /// Samples at 48 kHz, the unit of Ogg Opus granule positions.
    granule_scale: u64,
    pre_skip: u64,
    encoded: u64,
    real: u64,
    headers_sent: bool,
}

const OPUS_SERIAL: u32 = 0x5054_5453;

impl OggOpus {
    fn new(sample_rate: u32) -> Result<Self> {
        if ![8000, 12000, 16000, 24000, 48000].contains(&sample_rate) {
            bail!("Opus cannot encode {sample_rate} Hz audio")
        }
        let mut encoder =
            opus::Encoder::new(sample_rate, opus::Channels::Mono, opus::Application::Audio)?;
        encoder.set_bitrate(opus::Bitrate::Bits(48_000))?;
        let granule_scale = 48_000 / sample_rate as u64;
        let pre_skip = encoder.get_lookahead()? as u64 * granule_scale;
        Ok(Self {
            encoder,
            writer: ogg::PacketWriter::new(Vec::new()),
            pending: Vec::new(),
            frame: sample_rate as usize / 50,
            granule_scale,
            pre_skip,
            encoded: 0,
            real: 0,
            headers_sent: false,
        })
    }

    fn write_headers(&mut self) -> Result<()> {
        let mut head = Vec::with_capacity(19);
        head.extend_from_slice(b"OpusHead");
        head.push(1);
        head.push(1);
        head.extend_from_slice(&(self.pre_skip as u16).to_le_bytes());
        head.extend_from_slice(&((self.frame * 50) as u32).to_le_bytes());
        head.extend_from_slice(&0i16.to_le_bytes());
        head.push(0);
        let vendor = b"pocket-tts-server";
        let mut tags = Vec::new();
        tags.extend_from_slice(b"OpusTags");
        tags.extend_from_slice(&(vendor.len() as u32).to_le_bytes());
        tags.extend_from_slice(vendor);
        tags.extend_from_slice(&0u32.to_le_bytes());
        use ogg::PacketWriteEndInfo::EndPage;
        self.writer.write_packet(head, OPUS_SERIAL, EndPage, 0)?;
        self.writer.write_packet(tags, OPUS_SERIAL, EndPage, 0)?;
        self.headers_sent = true;
        Ok(())
    }

    fn encode_frames(&mut self, last: bool) -> Result<()> {
        use ogg::PacketWriteEndInfo::{EndPage, EndStream, NormalPacket};
        if last && !self.pending.len().is_multiple_of(self.frame) {
            let padded = self.pending.len().div_ceil(self.frame) * self.frame;
            self.pending.resize(padded, 0.0);
        }
        let frames = self.pending.len() / self.frame;
        if frames == 0 && last {
            // An Ogg stream needs a last page; end it on an empty packet.
            let granule = self.real * self.granule_scale + self.pre_skip;
            self.writer
                .write_packet(Vec::new(), OPUS_SERIAL, EndStream, granule)?;
            return Ok(());
        }
        for i in 0..frames {
            let samples = &self.pending[i * self.frame..(i + 1) * self.frame];
            let packet = self.encoder.encode_vec_float(samples, 4000)?;
            self.encoded += self.frame as u64;
            let mut granule = self.encoded * self.granule_scale + self.pre_skip;
            if last && i + 1 == frames {
                granule = self.real * self.granule_scale + self.pre_skip;
            }
            let end = match (i + 1 == frames, last) {
                (true, true) => EndStream,
                (true, false) => EndPage,
                _ => NormalPacket,
            };
            self.writer
                .write_packet(packet, OPUS_SERIAL, end, granule)?;
        }
        self.pending.drain(..frames * self.frame);
        Ok(())
    }

    fn take(&mut self) -> Vec<u8> {
        std::mem::take(self.writer.inner_mut())
    }
}

impl AudioEncoder for OggOpus {
    fn push(&mut self, pcm: &[f32]) -> Result<Vec<u8>> {
        if !self.headers_sent {
            self.write_headers()?;
        }
        self.real += pcm.len() as u64;
        self.pending.extend(pcm.iter().map(|s| s.clamp(-1.0, 1.0)));
        self.encode_frames(false)?;
        Ok(self.take())
    }

    fn finish(&mut self) -> Result<Vec<u8>> {
        if !self.headers_sent {
            self.write_headers()?;
        }
        // The encoder's lookahead is still inside it: push that much silence through.
        let lookahead = (self.pre_skip / self.granule_scale) as usize;
        self.pending.extend(std::iter::repeat_n(0.0, lookahead));
        self.encode_frames(true)?;
        Ok(self.take())
    }
}

/// FLAC with fixed 4096-sample blocks. The STREAMINFO block is sent first, before the length
/// and checksum are known, which the format allows (both zero mean "unknown").
struct Flac {
    config: flacenc::error::Verified<flacenc::config::Encoder>,
    stream_info: flacenc::component::StreamInfo,
    sample_rate: u32,
    pending: Vec<i32>,
    frame_number: usize,
    header_sent: bool,
}

const FLAC_BLOCK: usize = 4096;

impl Flac {
    fn new(sample_rate: u32) -> Result<Self> {
        use flacenc::error::Verify;
        let config = flacenc::config::Encoder::default()
            .into_verified()
            .map_err(|e| anyhow::anyhow!("FLAC encoder: {e:?}"))?;
        let stream_info = flacenc::component::StreamInfo::new(sample_rate as usize, 1, 16)
            .map_err(|e| anyhow::anyhow!("FLAC encoder: {e:?}"))?;
        Ok(Self {
            config,
            stream_info,
            sample_rate,
            pending: Vec::new(),
            frame_number: 0,
            header_sent: false,
        })
    }

    fn header(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(42);
        out.extend_from_slice(b"fLaC");
        out.push(0x80);
        out.extend_from_slice(&[0, 0, 34]);
        out.extend_from_slice(&(FLAC_BLOCK as u16).to_be_bytes());
        out.extend_from_slice(&(FLAC_BLOCK as u16).to_be_bytes());
        out.extend_from_slice(&[0; 6]);
        // 20 bits of sample rate, 3 of channels - 1 (0, mono), 5 of bits per sample - 1, 36 of
        // samples (0, unknown).
        let packed: u64 = ((self.sample_rate as u64) << 44) | (15u64 << 36);
        out.extend_from_slice(&packed.to_be_bytes());
        out.extend_from_slice(&[0; 16]);
        out
    }

    fn encode_block(&mut self, samples: &[i32]) -> Result<Vec<u8>> {
        use flacenc::component::BitRepr;
        use flacenc::source::Source;
        let mut source =
            flacenc::source::MemSource::from_samples(samples, 1, 16, self.sample_rate as usize);
        let mut frame_buf = flacenc::source::FrameBuf::with_size(1, samples.len())
            .map_err(|e| anyhow::anyhow!("FLAC encoder: {e:?}"))?;
        source
            .read_samples(samples.len(), &mut frame_buf)
            .map_err(|e| anyhow::anyhow!("FLAC encoder: {e:?}"))?;
        let frame = flacenc::encode_fixed_size_frame(
            &self.config,
            &frame_buf,
            self.frame_number,
            &self.stream_info,
        )
        .map_err(|e| anyhow::anyhow!("FLAC encoder: {e:?}"))?;
        self.frame_number += 1;
        let mut sink = flacenc::bitsink::ByteSink::new();
        frame
            .write(&mut sink)
            .map_err(|e| anyhow::anyhow!("FLAC encoder: {e:?}"))?;
        Ok(sink.as_slice().to_vec())
    }

    fn drain(&mut self, last: bool) -> Result<Vec<u8>> {
        let mut out = Vec::new();
        if !self.header_sent {
            out = self.header();
            self.header_sent = true;
        }
        while self.pending.len() >= FLAC_BLOCK {
            let block: Vec<i32> = self.pending.drain(..FLAC_BLOCK).collect();
            out.extend(self.encode_block(&block)?);
        }
        if last && !self.pending.is_empty() {
            let mut block = std::mem::take(&mut self.pending);
            // FLAC frames hold at least 16 samples.
            if block.len() < 16 {
                block.resize(16, 0);
            }
            out.extend(self.encode_block(&block)?);
        }
        Ok(out)
    }
}

impl AudioEncoder for Flac {
    fn push(&mut self, pcm: &[f32]) -> Result<Vec<u8>> {
        self.pending.extend(pcm.iter().map(|&s| to_i16(s) as i32));
        self.drain(false)
    }

    fn finish(&mut self) -> Result<Vec<u8>> {
        self.drain(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone(seconds: f32, sample_rate: u32) -> Vec<f32> {
        (0..(seconds * sample_rate as f32) as usize)
            .map(|i| (i as f32 * 440.0 * std::f32::consts::TAU / sample_rate as f32).sin() * 0.5)
            .collect()
    }

    fn encode_all(format: Format, pcm: &[f32]) -> Vec<u8> {
        let mut enc = encoder(format, 24000).unwrap();
        let mut out = Vec::new();
        for chunk in pcm.chunks(1920) {
            out.extend(enc.push(chunk).unwrap());
        }
        out.extend(enc.finish().unwrap());
        out
    }

    /// Decodes with symphonia, the library the server reads uploaded voices with.
    fn decode(bytes: Vec<u8>, ext: &str) -> (Vec<f32>, u32) {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(format!("a.{ext}"));
        std::fs::write(&path, bytes).unwrap();
        crate::engine::audio::audio_read(&path).unwrap()
    }

    #[test]
    fn formats_parse_case_insensitively() {
        assert_eq!(Format::parse("MP3"), Some(Format::Mp3));
        assert_eq!(Format::parse("ogg"), None);
        assert!(!Format::Aac.is_supported());
        assert!(encoder(Format::Aac, 24000).is_err());
    }

    #[test]
    fn pcm_is_16_bit_little_endian() {
        let bytes = encode_all(Format::Pcm, &[0.0, 1.0, -1.0, 2.0]);
        assert_eq!(bytes, [0, 0, 0xff, 0x7f, 0x01, 0x80, 0xff, 0x7f]);
    }

    #[test]
    fn streamed_wav_has_an_open_ended_header_and_decodes() {
        let pcm = tone(1.0, 24000);
        let bytes = encode_all(Format::Wav, &pcm);
        assert_eq!(&bytes[..4], b"RIFF");
        assert_eq!(&bytes[40..44], &u32::MAX.to_le_bytes());
        assert_eq!(bytes.len(), 44 + pcm.len() * 2);
    }

    #[test]
    fn every_format_round_trips_through_a_decoder() {
        let pcm = tone(1.5, 24000);
        for (format, tolerance) in [
            (Format::Wav, 0.0),
            (Format::Flac, 0.0),
            (Format::Mp3, 0.08),
            (Format::Opus, 0.08),
        ] {
            let bytes = encode_all(format, &pcm);
            let (decoded, rate) = if format == Format::Opus {
                (opus_decode(&bytes), 24000)
            } else {
                decode(bytes, format.extension())
            };
            let seconds = decoded.len() as f32 / rate as f32;
            assert!(
                (seconds - 1.5).abs() <= 0.06 + tolerance,
                "{format:?}: {seconds} s at {rate} Hz"
            );
            let energy = decoded.iter().map(|s| s * s).sum::<f32>() / decoded.len() as f32;
            assert!((energy - 0.125).abs() < 0.03, "{format:?}: energy {energy}");
        }
    }

    #[test]
    fn flac_is_lossless() {
        let pcm: Vec<f32> = tone(0.5, 24000)
            .iter()
            .map(|&s| to_i16(s) as f32 / 32767.0)
            .collect();
        let (decoded, rate) = decode(encode_all(Format::Flac, &pcm), "flac");
        assert_eq!(rate, 24000);
        assert_eq!(decoded.len(), pcm.len());
        for (a, b) in decoded.iter().zip(&pcm) {
            assert!((a - b).abs() < 1e-3);
        }
    }

    #[test]
    fn empty_input_still_makes_a_valid_stream() {
        for format in [
            Format::Wav,
            Format::Flac,
            Format::Mp3,
            Format::Opus,
            Format::Pcm,
        ] {
            let mut enc = encoder(format, 24000).unwrap();
            let bytes = enc.finish().unwrap();
            if format != Format::Pcm && format != Format::Mp3 {
                assert!(!bytes.is_empty(), "{format:?}");
            }
        }
    }

    fn opus_decode(bytes: &[u8]) -> Vec<f32> {
        let mut reader = ogg::PacketReader::new(std::io::Cursor::new(bytes));
        let mut decoder = opus::Decoder::new(24000, opus::Channels::Mono).unwrap();
        let mut out = Vec::new();
        let mut index = 0;
        let mut pre_skip = 0;
        let mut last_granule = 0;
        while let Some(packet) = reader.read_packet().unwrap() {
            if index == 0 {
                assert_eq!(&packet.data[..8], b"OpusHead");
                pre_skip = u16::from_le_bytes([packet.data[10], packet.data[11]]) as usize / 2;
            } else if index == 1 {
                assert_eq!(&packet.data[..8], b"OpusTags");
            } else if !packet.data.is_empty() {
                let mut buf = vec![0f32; 5760];
                let n = decoder.decode_float(&packet.data, &mut buf, false).unwrap();
                out.extend_from_slice(&buf[..n]);
            }
            last_granule = packet.absgp_page();
            index += 1;
        }
        let total = (last_granule as usize) / 2;
        out.truncate(total);
        out.drain(..pre_skip.min(out.len()));
        out
    }
}
