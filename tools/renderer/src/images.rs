//! RGBA8 processing on the calling Python worker, without a nested thread pool.
use anyhow::{Result, ensure};
use fast_image_resize::{
    PixelType, Resizer,
    images::{Image, ImageRef},
};
use pyo3::{prelude::*, types::PyBytes};
use std::cell::RefCell;

thread_local! {
    static RESIZER: RefCell<Resizer> = RefCell::new(Resizer::new());
}

fn byte_count([w, h]: [u32; 2]) -> Result<usize> {
    ensure!(
        (1..=4096).contains(&w) && (1..=4096).contains(&h),
        "invalid image dimensions"
    );
    Ok((w * h * 4) as usize)
}

#[pyfunction]
pub fn resize<'py>(
    py: Python<'py>,
    data: &[u8],
    src: [u32; 2],
    dst: [u32; 2],
) -> Result<Bound<'py, PyBytes>> {
    ensure!(data.len() == byte_count(src)?, "invalid RGBA length");
    let len = byte_count(dst)?;
    Ok(PyBytes::new_with(py, len, |output| {
        py.detach(|| -> Result<()> {
            let input = ImageRef::new(src[0], src[1], data, PixelType::U8x4)?;
            let mut target = Image::from_slice_u8(dst[0], dst[1], output, PixelType::U8x4)?;
            // The pinned crate defaults to Lanczos3 with alpha weighting.
            RESIZER.with_borrow_mut(|r| r.resize(&input, &mut target, None))?;
            Ok(())
        })?;
        Ok(())
    })?)
}

#[pyfunction]
pub fn fast_png<'py>(py: Python<'py>, data: &[u8], size: [u32; 2]) -> Result<Bound<'py, PyBytes>> {
    ensure!(data.len() == byte_count(size)?, "invalid RGBA length");
    let bytes = py.detach(|| -> Result<Vec<u8>> {
        let mut output = Vec::new();
        let mut encoder = png::Encoder::new(&mut output, size[0], size[1]);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_compression(png::Compression::Fast);
        let mut writer = encoder.write_header()?;
        writer.write_image_data(data)?;
        writer.finish()?;
        Ok(output)
    })?;
    Ok(PyBytes::new(py, &bytes))
}
