//! Desktop camera backend: nokhwa native (V4L2 on Linux, MediaFoundation on Windows,
//! AVFoundation on macOS). Uses only nokhwa's safe API.

use super::super::*;
use nokhwa::pixel_format::RgbAFormat;
use nokhwa::utils::{
    ApiBackend, CameraFormat, CameraIndex, FrameFormat, RequestedFormat, RequestedFormatType,
    Resolution,
};
use nokhwa::Camera as NokhwaDevice;

/// 720p is plenty for a QR symbol and keeps per-frame RGBA (~3.7 MB) and decode time low.
/// `Closest` lets the device pick its nearest supported format instead of failing on an
/// exact match.
fn requested() -> RequestedFormat<'static> {
    RequestedFormat::new::<RgbAFormat>(RequestedFormatType::Closest(CameraFormat::new(
        Resolution::new(1280, 720),
        FrameFormat::MJPEG,
        30,
    )))
}

/// Every enumerated device index. Enumeration order is not a usability signal: on Linux
/// a virtual/unplugged node can be listed first and fail to negotiate any format, while
/// a later real device works. Callers must try each index rather than trust the first.
fn candidate_indices() -> Result<Vec<CameraIndex>, Error> {
    let backend = nokhwa::native_api_backend().unwrap_or(ApiBackend::Auto);
    let devices = nokhwa::query(backend).map_err(|_| Error::Busy)?;
    if devices.is_empty() {
        return Err(Error::NotFound);
    }
    Ok(devices.into_iter().map(|d| d.index().clone()).collect())
}

pub fn available() -> bool {
    // Opening here would grab the device twice; just check that enumeration found one.
    // `open()` does the real format negotiation and reports Busy if none can stream.
    candidate_indices().is_ok()
}

pub fn open() -> Result<Box<dyn Camera>, Error> {
    let indices = candidate_indices()?;
    let mut last_error = Error::NotFound;
    for index in indices {
        match NokhwaDevice::new(index, requested())
            .and_then(|mut cam| cam.open_stream().map(|_| cam))
        {
            Ok(cam) => return Ok(Box::new(NokhwaCamera { cam })),
            Err(_) => last_error = Error::Busy, // this index is busy/unusable; try the next
        }
    }
    Err(last_error)
}

struct NokhwaCamera {
    cam: NokhwaDevice,
}

impl Camera for NokhwaCamera {
    fn next_frame(&mut self, _timeout: Duration) -> Result<Frame, Error> {
        // nokhwa's native V4L2/MSMF/AVFoundation `frame()` blocks until the next frame;
        // the scan loop runs on its own thread so that blocking never stalls the UI.
        let buffer = self.cam.frame().map_err(|_| Error::Frame)?;
        let (width, height) = (buffer.resolution().width_x, buffer.resolution().height_y);
        let img = buffer
            .decode_image::<RgbAFormat>()
            .map_err(|_| Error::Frame)?;
        Ok(Frame {
            width,
            height,
            rgba: img.into_raw(),
        })
    }
}
