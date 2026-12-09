//! RA2 HD fork (tools/ra2hd/README.md, topic 35): the HD movie pack's
//! decoder on Windows. A Media Foundation source reader decodes the H.264
//! video track and its video processor converts it to 32-bit RGB (BGRX),
//! which comes back as RGBA rows without padding.
//!
//! This file needs only std and the `windows` crate, so a scratch crate can
//! compile it on its own.

use std::path::Path;

use windows::Win32::Media::MediaFoundation::{
    IMF2DBuffer, IMFMediaBuffer, IMFSourceReader, MF_MT_DEFAULT_STRIDE, MF_MT_FRAME_SIZE,
    MF_MT_MAJOR_TYPE, MF_MT_SUBTYPE, MF_SOURCE_READER_ALL_STREAMS,
    MF_SOURCE_READER_ENABLE_VIDEO_PROCESSING, MF_SOURCE_READER_FIRST_VIDEO_STREAM,
    MF_SOURCE_READERF_ENDOFSTREAM, MF_SOURCE_READERF_ERROR, MF_VERSION, MFCreateAttributes,
    MFCreateMediaType, MFCreateSourceReaderFromURL, MFMediaType_Video, MFSTARTUP_FULL, MFShutdown,
    MFStartup, MFVideoFormat_RGB32,
};
use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx, CoUninitialize};
use windows::core::{HSTRING, Interface};

/// One decoded picture: its presentation time in seconds and its RGBA
/// pixels, `width * 4` bytes per row.
pub struct DecodedFrame {
    pub seconds: f64,
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

/// The video track of one movie file, read from its start. It lives on
/// the thread that opened it.
pub struct FrameReader {
    reader: Option<IMFSourceReader>,
    width: u32,
    height: u32,
    /// Rows run bottom to top when the output type's stride is negative.
    bottom_up: bool,
    com: bool,
}

const VIDEO_STREAM: u32 = MF_SOURCE_READER_FIRST_VIDEO_STREAM.0 as u32;

impl FrameReader {
    pub fn open(path: &Path) -> Result<Self, String> {
        // SAFETY: COM and Media Foundation are started for this thread and
        // shut down in `Drop`; every interface comes from those calls.
        unsafe {
            let com = CoInitializeEx(None, COINIT_MULTITHREADED).is_ok();
            let mut this = Self {
                reader: None,
                width: 0,
                height: 0,
                bottom_up: false,
                com,
            };
            MFStartup(MF_VERSION, MFSTARTUP_FULL).map_err(|e| e.to_string())?;
            let mut attributes = None;
            MFCreateAttributes(&mut attributes, 1).map_err(|e| e.to_string())?;
            let attributes = attributes.ok_or("no attributes")?;
            attributes
                .SetUINT32(&MF_SOURCE_READER_ENABLE_VIDEO_PROCESSING, 1)
                .map_err(|e| e.to_string())?;
            let url = HSTRING::from(path.as_os_str());
            let reader =
                MFCreateSourceReaderFromURL(&url, &attributes).map_err(|e| e.to_string())?;
            reader
                .SetStreamSelection(MF_SOURCE_READER_ALL_STREAMS.0 as u32, false)
                .map_err(|e| e.to_string())?;
            reader
                .SetStreamSelection(VIDEO_STREAM, true)
                .map_err(|e| e.to_string())?;
            let wanted = MFCreateMediaType().map_err(|e| e.to_string())?;
            wanted
                .SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)
                .map_err(|e| e.to_string())?;
            wanted
                .SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_RGB32)
                .map_err(|e| e.to_string())?;
            reader
                .SetCurrentMediaType(VIDEO_STREAM, None, &wanted)
                .map_err(|e| e.to_string())?;
            let current = reader
                .GetCurrentMediaType(VIDEO_STREAM)
                .map_err(|e| e.to_string())?;
            let size = current
                .GetUINT64(&MF_MT_FRAME_SIZE)
                .map_err(|e| e.to_string())?;
            this.width = (size >> 32) as u32;
            this.height = size as u32;
            // The stride attribute holds a signed value in a UINT32.
            this.bottom_up = current
                .GetUINT32(&MF_MT_DEFAULT_STRIDE)
                .is_ok_and(|stride| (stride as i32) < 0);
            if this.width == 0 || this.height == 0 {
                return Err("the movie has no frame size".into());
            }
            this.reader = Some(reader);
            Ok(this)
        }
    }

    /// The next picture, or `None` at the end of the track or on an error.
    pub fn next_frame(&mut self) -> Option<DecodedFrame> {
        let reader = self.reader.as_ref()?;
        // SAFETY: the locked buffer stays locked while its bytes are read,
        // and reads stay inside the locked length or the 2D pitch's rows.
        unsafe {
            loop {
                let mut flags = 0u32;
                let mut timestamp = 0i64;
                let mut sample = None;
                reader
                    .ReadSample(
                        VIDEO_STREAM,
                        0,
                        None,
                        Some(&mut flags),
                        Some(&mut timestamp),
                        Some(&mut sample),
                    )
                    .ok()?;
                let ended = MF_SOURCE_READERF_ENDOFSTREAM.0 as u32;
                let failed = MF_SOURCE_READERF_ERROR.0 as u32;
                if flags & (ended | failed) != 0 {
                    return None;
                }
                let Some(sample) = sample else { continue };
                let buffer = sample.ConvertToContiguousBuffer().ok()?;
                let rgba = self.copy_buffer(&buffer)?;
                return Some(DecodedFrame {
                    seconds: timestamp as f64 / 10_000_000.0,
                    width: self.width,
                    height: self.height,
                    rgba,
                });
            }
        }
    }

    /// The buffer's BGRX rows as packed RGBA.
    unsafe fn copy_buffer(&self, buffer: &IMFMediaBuffer) -> Option<Vec<u8>> {
        let (width, height) = (self.width as usize, self.height as usize);
        let mut rgba = vec![0u8; width * height * 4];
        // SAFETY: see `next_frame`.
        unsafe {
            if let Ok(buffer_2d) = buffer.cast::<IMF2DBuffer>() {
                let mut scan0 = std::ptr::null_mut();
                let mut pitch = 0i32;
                buffer_2d.Lock2D(&mut scan0, &mut pitch).ok()?;
                if !scan0.is_null() && pitch.unsigned_abs() as usize >= width * 4 {
                    for (row, out) in rgba.chunks_exact_mut(width * 4).enumerate() {
                        let start = scan0.offset(row as isize * pitch as isize);
                        let line = std::slice::from_raw_parts(start, width * 4);
                        bgrx_row_to_rgba(line, out);
                    }
                }
                let _ = buffer_2d.Unlock2D();
                return Some(rgba);
            }
            let mut data = std::ptr::null_mut();
            let mut length = 0u32;
            buffer.Lock(&mut data, None, Some(&mut length)).ok()?;
            let stride = width * 4;
            if !data.is_null() && length as usize >= stride * height {
                let source = std::slice::from_raw_parts(data, stride * height);
                for (row, out) in rgba.chunks_exact_mut(stride).enumerate() {
                    let line = if self.bottom_up {
                        height - 1 - row
                    } else {
                        row
                    };
                    bgrx_row_to_rgba(&source[line * stride..(line + 1) * stride], out);
                }
            }
            let _ = buffer.Unlock();
        }
        Some(rgba)
    }
}

impl Drop for FrameReader {
    fn drop(&mut self) {
        self.reader = None;
        // SAFETY: balances `open`'s MFStartup and CoInitializeEx.
        unsafe {
            let _ = MFShutdown();
            if self.com {
                CoUninitialize();
            }
        }
    }
}

fn bgrx_row_to_rgba(line: &[u8], out: &mut [u8]) {
    for (o, i) in out.chunks_exact_mut(4).zip(line.chunks_exact(4)) {
        o[0] = i[2];
        o[1] = i[1];
        o[2] = i[0];
        o[3] = 0xff;
    }
}
