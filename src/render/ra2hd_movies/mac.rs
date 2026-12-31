//! RA2 HD fork (tools/ra2hd/README.md, topic 35): the HD movie pack's
//! decoder on macOS. AVFoundation's asset reader decodes the H.264 video
//! track (VideoToolbox, in hardware) to 32-bit BGRA frames, which come
//! back as RGBA rows without padding.
//!
//! This file needs only std and the objc2 crates, so a scratch crate can
//! compile and test it on its own.

use std::path::Path;

use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2_av_foundation::{
    AVAssetReader, AVAssetReaderStatus, AVAssetReaderTrackOutput, AVMediaTypeVideo, AVURLAsset,
};
use objc2_core_video::{
    CVPixelBufferGetBaseAddress, CVPixelBufferGetBytesPerRow, CVPixelBufferGetHeight,
    CVPixelBufferGetWidth, CVPixelBufferLockBaseAddress, CVPixelBufferLockFlags,
    CVPixelBufferUnlockBaseAddress, kCVPixelBufferPixelFormatTypeKey, kCVPixelFormatType_32BGRA,
};
use objc2_foundation::{NSDictionary, NSNumber, NSString, NSURL};

/// One decoded picture: its presentation time in seconds and its RGBA
/// pixels, `width * 4` bytes per row.
pub struct DecodedFrame {
    pub seconds: f64,
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

/// The video track of one movie file, read from its start.
pub struct FrameReader {
    reader: Retained<AVAssetReader>,
    output: Retained<AVAssetReaderTrackOutput>,
}

impl FrameReader {
    pub fn open(path: &Path) -> Result<Self, String> {
        let path = path.to_str().ok_or("movie path is not UTF-8")?;
        // SAFETY: plain AVFoundation calls on objects this function owns;
        // the options dictionary holds an NSNumber for its one CFString key,
        // which is toll-free bridged to NSString.
        unsafe {
            let url = NSURL::fileURLWithPath(&NSString::from_str(path));
            let asset = AVURLAsset::URLAssetWithURL_options(&url, None);
            let media_type = AVMediaTypeVideo.ok_or("AVMediaTypeVideo is missing")?;
            #[allow(deprecated)]
            let tracks = asset.tracksWithMediaType(media_type);
            let track = tracks.firstObject().ok_or("the movie has no video track")?;
            let reader = AVAssetReader::assetReaderWithAsset_error(&asset)
                .map_err(|error| error.localizedDescription().to_string())?;
            let key: &NSString =
                &*(std::ptr::from_ref(kCVPixelBufferPixelFormatTypeKey).cast::<NSString>());
            let format = NSNumber::new_u32(kCVPixelFormatType_32BGRA);
            let value: &AnyObject = &format;
            let settings = NSDictionary::<NSString, AnyObject>::from_slices(&[key], &[value]);
            let output = AVAssetReaderTrackOutput::assetReaderTrackOutputWithTrack_outputSettings(
                &track,
                Some(&settings),
            );
            output.setAlwaysCopiesSampleData(false);
            if !reader.canAddOutput(&output) {
                return Err("the reader takes no BGRA output".into());
            }
            reader.addOutput(&output);
            if !reader.startReading() {
                let reason = reader
                    .error()
                    .map(|error| error.localizedDescription().to_string())
                    .unwrap_or_default();
                return Err(format!("reading did not start: {reason}"));
            }
            Ok(Self { reader, output })
        }
    }

    /// Why the pictures ended before the track did, once [`Self::next_frame`]
    /// has answered `None`; `None` at the track's own end.
    pub fn failure(&self) -> Option<String> {
        // SAFETY: plain property reads on the reader this object owns.
        unsafe {
            match self.reader.status() {
                AVAssetReaderStatus::Completed => None,
                AVAssetReaderStatus::Reading => Some("a picture could not be read".into()),
                _ => Some(self.reader.error().map_or_else(
                    || "the reader stopped".into(),
                    |error| error.localizedDescription().to_string(),
                )),
            }
        }
    }

    /// The next picture, or `None` at the end of the track or on an error.
    pub fn next_frame(&mut self) -> Option<DecodedFrame> {
        // SAFETY: the sample buffer and its pixel buffer stay retained while
        // the locked base address is read; reads stay inside the locked
        // planes' `bytes_per_row * height` bytes.
        unsafe {
            let sample = self.output.copyNextSampleBuffer()?;
            let seconds = sample.presentation_time_stamp().seconds();
            let Some(image) = sample.image_buffer() else {
                if self.reader.status() != AVAssetReaderStatus::Reading {
                    return None;
                }
                return self.next_frame();
            };
            if CVPixelBufferLockBaseAddress(&image, CVPixelBufferLockFlags::ReadOnly) != 0 {
                return None;
            }
            let width = CVPixelBufferGetWidth(&image);
            let height = CVPixelBufferGetHeight(&image);
            let stride = CVPixelBufferGetBytesPerRow(&image);
            let base = CVPixelBufferGetBaseAddress(&image)
                .cast::<u8>()
                .cast_const();
            let mut rgba = vec![0u8; width * height * 4];
            if !base.is_null() && stride >= width * 4 {
                let source = std::slice::from_raw_parts(base, stride * height);
                bgra_rows_to_rgba(source, stride, width, &mut rgba);
            }
            CVPixelBufferUnlockBaseAddress(&image, CVPixelBufferLockFlags::ReadOnly);
            Some(DecodedFrame {
                seconds,
                width: width as u32,
                height: height as u32,
                rgba,
            })
        }
    }
}

/// Copy BGRA rows `stride` bytes apart into packed RGBA, alpha opaque.
pub fn bgra_rows_to_rgba(source: &[u8], stride: usize, width: usize, out: &mut [u8]) {
    for (row, out_row) in out.chunks_exact_mut(width * 4).enumerate() {
        let start = row * stride;
        let Some(in_row) = source.get(start..start + width * 4) else {
            break;
        };
        for (o, i) in out_row.chunks_exact_mut(4).zip(in_row.chunks_exact(4)) {
            o[0] = i[2];
            o[1] = i[1];
            o[2] = i[0];
            o[3] = 0xff;
        }
    }
}
