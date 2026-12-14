// use anyhow::Result;
// use braille_img::{Config, DitherMode};
// use image::{DynamicImage, ImageFormat, ImageResult, load_from_memory_with_format};

// use crate::{PokédexNumber, side_by_side_strings, sprites};

// /// Contains all the Pokemon sprites as PNG images.
// /// The images have been stored as byte slices but can be trivially converted
// /// using helper functions in this crate.
// pub mod raw {
//     #[rustfmt::skip]
//     pub const COLOR_BACKS: [&[u8]; 151] = [
//         include_bytes!("../sprites/color_backs/1.png"),
//         include_bytes!("../sprites/color_backs/2.png"),
//         include_bytes!("../sprites/color_backs/3.png"),
//         include_bytes!("../sprites/color_backs/4.png"),
//         include_bytes!("../sprites/color_backs/5.png"),
//         include_bytes!("../sprites/color_backs/6.png"),
//         include_bytes!("../sprites/color_backs/7.png"),
//         include_bytes!("../sprites/color_backs/8.png"),
//         include_bytes!("../sprites/color_backs/9.png"),
//         include_bytes!("../sprites/color_backs/10.png"),
//         include_bytes!("../sprites/color_backs/11.png"),
//         include_bytes!("../sprites/color_backs/12.png"),
//         include_bytes!("../sprites/color_backs/13.png"),
//         include_bytes!("../sprites/color_backs/14.png"),
//         include_bytes!("../sprites/color_backs/15.png"),
//         include_bytes!("../sprites/color_backs/16.png"),
//         include_bytes!("../sprites/color_backs/17.png"),
//         include_bytes!("../sprites/color_backs/18.png"),
//         include_bytes!("../sprites/color_backs/19.png"),
//         include_bytes!("../sprites/color_backs/20.png"),
//         include_bytes!("../sprites/color_backs/21.png"),
//         include_bytes!("../sprites/color_backs/22.png"),
//         include_bytes!("../sprites/color_backs/23.png"),
//         include_bytes!("../sprites/color_backs/24.png"),
//         include_bytes!("../sprites/color_backs/25.png"),
//         include_bytes!("../sprites/color_backs/26.png"),
//         include_bytes!("../sprites/color_backs/27.png"),
//         include_bytes!("../sprites/color_backs/28.png"),
//         include_bytes!("../sprites/color_backs/29.png"),
//         include_bytes!("../sprites/color_backs/30.png"),
//         include_bytes!("../sprites/color_backs/31.png"),
//         include_bytes!("../sprites/color_backs/32.png"),
//         include_bytes!("../sprites/color_backs/33.png"),
//         include_bytes!("../sprites/color_backs/34.png"),
//         include_bytes!("../sprites/color_backs/35.png"),
//         include_bytes!("../sprites/color_backs/36.png"),
//         include_bytes!("../sprites/color_backs/37.png"),
//         include_bytes!("../sprites/color_backs/38.png"),
//         include_bytes!("../sprites/color_backs/39.png"),
//         include_bytes!("../sprites/color_backs/40.png"),
//         include_bytes!("../sprites/color_backs/41.png"),
//         include_bytes!("../sprites/color_backs/42.png"),
//         include_bytes!("../sprites/color_backs/43.png"),
//         include_bytes!("../sprites/color_backs/44.png"),
//         include_bytes!("../sprites/color_backs/45.png"),
//         include_bytes!("../sprites/color_backs/46.png"),
//         include_bytes!("../sprites/color_backs/47.png"),
//         include_bytes!("../sprites/color_backs/48.png"),
//         include_bytes!("../sprites/color_backs/49.png"),
//         include_bytes!("../sprites/color_backs/50.png"),
//         include_bytes!("../sprites/color_backs/51.png"),
//         include_bytes!("../sprites/color_backs/52.png"),
//         include_bytes!("../sprites/color_backs/53.png"),
//         include_bytes!("../sprites/color_backs/54.png"),
//         include_bytes!("../sprites/color_backs/55.png"),
//         include_bytes!("../sprites/color_backs/56.png"),
//         include_bytes!("../sprites/color_backs/57.png"),
//         include_bytes!("../sprites/color_backs/58.png"),
//         include_bytes!("../sprites/color_backs/59.png"),
//         include_bytes!("../sprites/color_backs/60.png"),
//         include_bytes!("../sprites/color_backs/61.png"),
//         include_bytes!("../sprites/color_backs/62.png"),
//         include_bytes!("../sprites/color_backs/63.png"),
//         include_bytes!("../sprites/color_backs/64.png"),
//         include_bytes!("../sprites/color_backs/65.png"),
//         include_bytes!("../sprites/color_backs/66.png"),
//         include_bytes!("../sprites/color_backs/67.png"),
//         include_bytes!("../sprites/color_backs/68.png"),
//         include_bytes!("../sprites/color_backs/69.png"),
//         include_bytes!("../sprites/color_backs/70.png"),
//         include_bytes!("../sprites/color_backs/71.png"),
//         include_bytes!("../sprites/color_backs/72.png"),
//         include_bytes!("../sprites/color_backs/73.png"),
//         include_bytes!("../sprites/color_backs/74.png"),
//         include_bytes!("../sprites/color_backs/75.png"),
//         include_bytes!("../sprites/color_backs/76.png"),
//         include_bytes!("../sprites/color_backs/77.png"),
//         include_bytes!("../sprites/color_backs/78.png"),
//         include_bytes!("../sprites/color_backs/79.png"),
//         include_bytes!("../sprites/color_backs/80.png"),
//         include_bytes!("../sprites/color_backs/81.png"),
//         include_bytes!("../sprites/color_backs/82.png"),
//         include_bytes!("../sprites/color_backs/83.png"),
//         include_bytes!("../sprites/color_backs/84.png"),
//         include_bytes!("../sprites/color_backs/85.png"),
//         include_bytes!("../sprites/color_backs/86.png"),
//         include_bytes!("../sprites/color_backs/87.png"),
//         include_bytes!("../sprites/color_backs/88.png"),
//         include_bytes!("../sprites/color_backs/89.png"),
//         include_bytes!("../sprites/color_backs/90.png"),
//         include_bytes!("../sprites/color_backs/91.png"),
//         include_bytes!("../sprites/color_backs/92.png"),
//         include_bytes!("../sprites/color_backs/93.png"),
//         include_bytes!("../sprites/color_backs/94.png"),
//         include_bytes!("../sprites/color_backs/95.png"),
//         include_bytes!("../sprites/color_backs/96.png"),
//         include_bytes!("../sprites/color_backs/97.png"),
//         include_bytes!("../sprites/color_backs/98.png"),
//         include_bytes!("../sprites/color_backs/99.png"),
//         include_bytes!("../sprites/color_backs/100.png"),
//         include_bytes!("../sprites/color_backs/101.png"),
//         include_bytes!("../sprites/color_backs/102.png"),
//         include_bytes!("../sprites/color_backs/103.png"),
//         include_bytes!("../sprites/color_backs/104.png"),
//         include_bytes!("../sprites/color_backs/105.png"),
//         include_bytes!("../sprites/color_backs/106.png"),
//         include_bytes!("../sprites/color_backs/107.png"),
//         include_bytes!("../sprites/color_backs/108.png"),
//         include_bytes!("../sprites/color_backs/109.png"),
//         include_bytes!("../sprites/color_backs/110.png"),
//         include_bytes!("../sprites/color_backs/111.png"),
//         include_bytes!("../sprites/color_backs/112.png"),
//         include_bytes!("../sprites/color_backs/113.png"),
//         include_bytes!("../sprites/color_backs/114.png"),
//         include_bytes!("../sprites/color_backs/115.png"),
//         include_bytes!("../sprites/color_backs/116.png"),
//         include_bytes!("../sprites/color_backs/117.png"),
//         include_bytes!("../sprites/color_backs/118.png"),
//         include_bytes!("../sprites/color_backs/119.png"),
//         include_bytes!("../sprites/color_backs/120.png"),
//         include_bytes!("../sprites/color_backs/121.png"),
//         include_bytes!("../sprites/color_backs/122.png"),
//         include_bytes!("../sprites/color_backs/123.png"),
//         include_bytes!("../sprites/color_backs/124.png"),
//         include_bytes!("../sprites/color_backs/125.png"),
//         include_bytes!("../sprites/color_backs/126.png"),
//         include_bytes!("../sprites/color_backs/127.png"),
//         include_bytes!("../sprites/color_backs/128.png"),
//         include_bytes!("../sprites/color_backs/129.png"),
//         include_bytes!("../sprites/color_backs/130.png"),
//         include_bytes!("../sprites/color_backs/131.png"),
//         include_bytes!("../sprites/color_backs/132.png"),
//         include_bytes!("../sprites/color_backs/133.png"),
//         include_bytes!("../sprites/color_backs/134.png"),
//         include_bytes!("../sprites/color_backs/135.png"),
//         include_bytes!("../sprites/color_backs/136.png"),
//         include_bytes!("../sprites/color_backs/137.png"),
//         include_bytes!("../sprites/color_backs/138.png"),
//         include_bytes!("../sprites/color_backs/139.png"),
//         include_bytes!("../sprites/color_backs/140.png"),
//         include_bytes!("../sprites/color_backs/141.png"),
//         include_bytes!("../sprites/color_backs/142.png"),
//         include_bytes!("../sprites/color_backs/143.png"),
//         include_bytes!("../sprites/color_backs/144.png"),
//         include_bytes!("../sprites/color_backs/145.png"),
//         include_bytes!("../sprites/color_backs/146.png"),
//         include_bytes!("../sprites/color_backs/147.png"),
//         include_bytes!("../sprites/color_backs/148.png"),
//         include_bytes!("../sprites/color_backs/149.png"),
//         include_bytes!("../sprites/color_backs/150.png"),
//         include_bytes!("../sprites/color_backs/151.png"),
//     ];
//     #[rustfmt::skip]
//     pub const COLOR_FRONTS: [&[u8]; 151] = [
//         include_bytes!("../sprites/color_fronts/1.png"),
//         include_bytes!("../sprites/color_fronts/2.png"),
//         include_bytes!("../sprites/color_fronts/3.png"),
//         include_bytes!("../sprites/color_fronts/4.png"),
//         include_bytes!("../sprites/color_fronts/5.png"),
//         include_bytes!("../sprites/color_fronts/6.png"),
//         include_bytes!("../sprites/color_fronts/7.png"),
//         include_bytes!("../sprites/color_fronts/8.png"),
//         include_bytes!("../sprites/color_fronts/9.png"),
//         include_bytes!("../sprites/color_fronts/10.png"),
//         include_bytes!("../sprites/color_fronts/11.png"),
//         include_bytes!("../sprites/color_fronts/12.png"),
//         include_bytes!("../sprites/color_fronts/13.png"),
//         include_bytes!("../sprites/color_fronts/14.png"),
//         include_bytes!("../sprites/color_fronts/15.png"),
//         include_bytes!("../sprites/color_fronts/16.png"),
//         include_bytes!("../sprites/color_fronts/17.png"),
//         include_bytes!("../sprites/color_fronts/18.png"),
//         include_bytes!("../sprites/color_fronts/19.png"),
//         include_bytes!("../sprites/color_fronts/20.png"),
//         include_bytes!("../sprites/color_fronts/21.png"),
//         include_bytes!("../sprites/color_fronts/22.png"),
//         include_bytes!("../sprites/color_fronts/23.png"),
//         include_bytes!("../sprites/color_fronts/24.png"),
//         include_bytes!("../sprites/color_fronts/25.png"),
//         include_bytes!("../sprites/color_fronts/26.png"),
//         include_bytes!("../sprites/color_fronts/27.png"),
//         include_bytes!("../sprites/color_fronts/28.png"),
//         include_bytes!("../sprites/color_fronts/29.png"),
//         include_bytes!("../sprites/color_fronts/30.png"),
//         include_bytes!("../sprites/color_fronts/31.png"),
//         include_bytes!("../sprites/color_fronts/32.png"),
//         include_bytes!("../sprites/color_fronts/33.png"),
//         include_bytes!("../sprites/color_fronts/34.png"),
//         include_bytes!("../sprites/color_fronts/35.png"),
//         include_bytes!("../sprites/color_fronts/36.png"),
//         include_bytes!("../sprites/color_fronts/37.png"),
//         include_bytes!("../sprites/color_fronts/38.png"),
//         include_bytes!("../sprites/color_fronts/39.png"),
//         include_bytes!("../sprites/color_fronts/40.png"),
//         include_bytes!("../sprites/color_fronts/41.png"),
//         include_bytes!("../sprites/color_fronts/42.png"),
//         include_bytes!("../sprites/color_fronts/43.png"),
//         include_bytes!("../sprites/color_fronts/44.png"),
//         include_bytes!("../sprites/color_fronts/45.png"),
//         include_bytes!("../sprites/color_fronts/46.png"),
//         include_bytes!("../sprites/color_fronts/47.png"),
//         include_bytes!("../sprites/color_fronts/48.png"),
//         include_bytes!("../sprites/color_fronts/49.png"),
//         include_bytes!("../sprites/color_fronts/50.png"),
//         include_bytes!("../sprites/color_fronts/51.png"),
//         include_bytes!("../sprites/color_fronts/52.png"),
//         include_bytes!("../sprites/color_fronts/53.png"),
//         include_bytes!("../sprites/color_fronts/54.png"),
//         include_bytes!("../sprites/color_fronts/55.png"),
//         include_bytes!("../sprites/color_fronts/56.png"),
//         include_bytes!("../sprites/color_fronts/57.png"),
//         include_bytes!("../sprites/color_fronts/58.png"),
//         include_bytes!("../sprites/color_fronts/59.png"),
//         include_bytes!("../sprites/color_fronts/60.png"),
//         include_bytes!("../sprites/color_fronts/61.png"),
//         include_bytes!("../sprites/color_fronts/62.png"),
//         include_bytes!("../sprites/color_fronts/63.png"),
//         include_bytes!("../sprites/color_fronts/64.png"),
//         include_bytes!("../sprites/color_fronts/65.png"),
//         include_bytes!("../sprites/color_fronts/66.png"),
//         include_bytes!("../sprites/color_fronts/67.png"),
//         include_bytes!("../sprites/color_fronts/68.png"),
//         include_bytes!("../sprites/color_fronts/69.png"),
//         include_bytes!("../sprites/color_fronts/70.png"),
//         include_bytes!("../sprites/color_fronts/71.png"),
//         include_bytes!("../sprites/color_fronts/72.png"),
//         include_bytes!("../sprites/color_fronts/73.png"),
//         include_bytes!("../sprites/color_fronts/74.png"),
//         include_bytes!("../sprites/color_fronts/75.png"),
//         include_bytes!("../sprites/color_fronts/76.png"),
//         include_bytes!("../sprites/color_fronts/77.png"),
//         include_bytes!("../sprites/color_fronts/78.png"),
//         include_bytes!("../sprites/color_fronts/79.png"),
//         include_bytes!("../sprites/color_fronts/80.png"),
//         include_bytes!("../sprites/color_fronts/81.png"),
//         include_bytes!("../sprites/color_fronts/82.png"),
//         include_bytes!("../sprites/color_fronts/83.png"),
//         include_bytes!("../sprites/color_fronts/84.png"),
//         include_bytes!("../sprites/color_fronts/85.png"),
//         include_bytes!("../sprites/color_fronts/86.png"),
//         include_bytes!("../sprites/color_fronts/87.png"),
//         include_bytes!("../sprites/color_fronts/88.png"),
//         include_bytes!("../sprites/color_fronts/89.png"),
//         include_bytes!("../sprites/color_fronts/90.png"),
//         include_bytes!("../sprites/color_fronts/91.png"),
//         include_bytes!("../sprites/color_fronts/92.png"),
//         include_bytes!("../sprites/color_fronts/93.png"),
//         include_bytes!("../sprites/color_fronts/94.png"),
//         include_bytes!("../sprites/color_fronts/95.png"),
//         include_bytes!("../sprites/color_fronts/96.png"),
//         include_bytes!("../sprites/color_fronts/97.png"),
//         include_bytes!("../sprites/color_fronts/98.png"),
//         include_bytes!("../sprites/color_fronts/99.png"),
//         include_bytes!("../sprites/color_fronts/100.png"),
//         include_bytes!("../sprites/color_fronts/101.png"),
//         include_bytes!("../sprites/color_fronts/102.png"),
//         include_bytes!("../sprites/color_fronts/103.png"),
//         include_bytes!("../sprites/color_fronts/104.png"),
//         include_bytes!("../sprites/color_fronts/105.png"),
//         include_bytes!("../sprites/color_fronts/106.png"),
//         include_bytes!("../sprites/color_fronts/107.png"),
//         include_bytes!("../sprites/color_fronts/108.png"),
//         include_bytes!("../sprites/color_fronts/109.png"),
//         include_bytes!("../sprites/color_fronts/110.png"),
//         include_bytes!("../sprites/color_fronts/111.png"),
//         include_bytes!("../sprites/color_fronts/112.png"),
//         include_bytes!("../sprites/color_fronts/113.png"),
//         include_bytes!("../sprites/color_fronts/114.png"),
//         include_bytes!("../sprites/color_fronts/115.png"),
//         include_bytes!("../sprites/color_fronts/116.png"),
//         include_bytes!("../sprites/color_fronts/117.png"),
//         include_bytes!("../sprites/color_fronts/118.png"),
//         include_bytes!("../sprites/color_fronts/119.png"),
//         include_bytes!("../sprites/color_fronts/120.png"),
//         include_bytes!("../sprites/color_fronts/121.png"),
//         include_bytes!("../sprites/color_fronts/122.png"),
//         include_bytes!("../sprites/color_fronts/123.png"),
//         include_bytes!("../sprites/color_fronts/124.png"),
//         include_bytes!("../sprites/color_fronts/125.png"),
//         include_bytes!("../sprites/color_fronts/126.png"),
//         include_bytes!("../sprites/color_fronts/127.png"),
//         include_bytes!("../sprites/color_fronts/128.png"),
//         include_bytes!("../sprites/color_fronts/129.png"),
//         include_bytes!("../sprites/color_fronts/130.png"),
//         include_bytes!("../sprites/color_fronts/131.png"),
//         include_bytes!("../sprites/color_fronts/132.png"),
//         include_bytes!("../sprites/color_fronts/133.png"),
//         include_bytes!("../sprites/color_fronts/134.png"),
//         include_bytes!("../sprites/color_fronts/135.png"),
//         include_bytes!("../sprites/color_fronts/136.png"),
//         include_bytes!("../sprites/color_fronts/137.png"),
//         include_bytes!("../sprites/color_fronts/138.png"),
//         include_bytes!("../sprites/color_fronts/139.png"),
//         include_bytes!("../sprites/color_fronts/140.png"),
//         include_bytes!("../sprites/color_fronts/141.png"),
//         include_bytes!("../sprites/color_fronts/142.png"),
//         include_bytes!("../sprites/color_fronts/143.png"),
//         include_bytes!("../sprites/color_fronts/144.png"),
//         include_bytes!("../sprites/color_fronts/145.png"),
//         include_bytes!("../sprites/color_fronts/146.png"),
//         include_bytes!("../sprites/color_fronts/147.png"),
//         include_bytes!("../sprites/color_fronts/148.png"),
//         include_bytes!("../sprites/color_fronts/149.png"),
//         include_bytes!("../sprites/color_fronts/150.png"),
//         include_bytes!("../sprites/color_fronts/151.png"),
//     ];
//     #[rustfmt::skip]
//     pub const COLOR_TRANSPARENT_BACKS: [&[u8]; 151] = [
//         include_bytes!("../sprites/color_transparent_backs/1.png"),
//         include_bytes!("../sprites/color_transparent_backs/2.png"),
//         include_bytes!("../sprites/color_transparent_backs/3.png"),
//         include_bytes!("../sprites/color_transparent_backs/4.png"),
//         include_bytes!("../sprites/color_transparent_backs/5.png"),
//         include_bytes!("../sprites/color_transparent_backs/6.png"),
//         include_bytes!("../sprites/color_transparent_backs/7.png"),
//         include_bytes!("../sprites/color_transparent_backs/8.png"),
//         include_bytes!("../sprites/color_transparent_backs/9.png"),
//         include_bytes!("../sprites/color_transparent_backs/10.png"),
//         include_bytes!("../sprites/color_transparent_backs/11.png"),
//         include_bytes!("../sprites/color_transparent_backs/12.png"),
//         include_bytes!("../sprites/color_transparent_backs/13.png"),
//         include_bytes!("../sprites/color_transparent_backs/14.png"),
//         include_bytes!("../sprites/color_transparent_backs/15.png"),
//         include_bytes!("../sprites/color_transparent_backs/16.png"),
//         include_bytes!("../sprites/color_transparent_backs/17.png"),
//         include_bytes!("../sprites/color_transparent_backs/18.png"),
//         include_bytes!("../sprites/color_transparent_backs/19.png"),
//         include_bytes!("../sprites/color_transparent_backs/20.png"),
//         include_bytes!("../sprites/color_transparent_backs/21.png"),
//         include_bytes!("../sprites/color_transparent_backs/22.png"),
//         include_bytes!("../sprites/color_transparent_backs/23.png"),
//         include_bytes!("../sprites/color_transparent_backs/24.png"),
//         include_bytes!("../sprites/color_transparent_backs/25.png"),
//         include_bytes!("../sprites/color_transparent_backs/26.png"),
//         include_bytes!("../sprites/color_transparent_backs/27.png"),
//         include_bytes!("../sprites/color_transparent_backs/28.png"),
//         include_bytes!("../sprites/color_transparent_backs/29.png"),
//         include_bytes!("../sprites/color_transparent_backs/30.png"),
//         include_bytes!("../sprites/color_transparent_backs/31.png"),
//         include_bytes!("../sprites/color_transparent_backs/32.png"),
//         include_bytes!("../sprites/color_transparent_backs/33.png"),
//         include_bytes!("../sprites/color_transparent_backs/34.png"),
//         include_bytes!("../sprites/color_transparent_backs/35.png"),
//         include_bytes!("../sprites/color_transparent_backs/36.png"),
//         include_bytes!("../sprites/color_transparent_backs/37.png"),
//         include_bytes!("../sprites/color_transparent_backs/38.png"),
//         include_bytes!("../sprites/color_transparent_backs/39.png"),
//         include_bytes!("../sprites/color_transparent_backs/40.png"),
//         include_bytes!("../sprites/color_transparent_backs/41.png"),
//         include_bytes!("../sprites/color_transparent_backs/42.png"),
//         include_bytes!("../sprites/color_transparent_backs/43.png"),
//         include_bytes!("../sprites/color_transparent_backs/44.png"),
//         include_bytes!("../sprites/color_transparent_backs/45.png"),
//         include_bytes!("../sprites/color_transparent_backs/46.png"),
//         include_bytes!("../sprites/color_transparent_backs/47.png"),
//         include_bytes!("../sprites/color_transparent_backs/48.png"),
//         include_bytes!("../sprites/color_transparent_backs/49.png"),
//         include_bytes!("../sprites/color_transparent_backs/50.png"),
//         include_bytes!("../sprites/color_transparent_backs/51.png"),
//         include_bytes!("../sprites/color_transparent_backs/52.png"),
//         include_bytes!("../sprites/color_transparent_backs/53.png"),
//         include_bytes!("../sprites/color_transparent_backs/54.png"),
//         include_bytes!("../sprites/color_transparent_backs/55.png"),
//         include_bytes!("../sprites/color_transparent_backs/56.png"),
//         include_bytes!("../sprites/color_transparent_backs/57.png"),
//         include_bytes!("../sprites/color_transparent_backs/58.png"),
//         include_bytes!("../sprites/color_transparent_backs/59.png"),
//         include_bytes!("../sprites/color_transparent_backs/60.png"),
//         include_bytes!("../sprites/color_transparent_backs/61.png"),
//         include_bytes!("../sprites/color_transparent_backs/62.png"),
//         include_bytes!("../sprites/color_transparent_backs/63.png"),
//         include_bytes!("../sprites/color_transparent_backs/64.png"),
//         include_bytes!("../sprites/color_transparent_backs/65.png"),
//         include_bytes!("../sprites/color_transparent_backs/66.png"),
//         include_bytes!("../sprites/color_transparent_backs/67.png"),
//         include_bytes!("../sprites/color_transparent_backs/68.png"),
//         include_bytes!("../sprites/color_transparent_backs/69.png"),
//         include_bytes!("../sprites/color_transparent_backs/70.png"),
//         include_bytes!("../sprites/color_transparent_backs/71.png"),
//         include_bytes!("../sprites/color_transparent_backs/72.png"),
//         include_bytes!("../sprites/color_transparent_backs/73.png"),
//         include_bytes!("../sprites/color_transparent_backs/74.png"),
//         include_bytes!("../sprites/color_transparent_backs/75.png"),
//         include_bytes!("../sprites/color_transparent_backs/76.png"),
//         include_bytes!("../sprites/color_transparent_backs/77.png"),
//         include_bytes!("../sprites/color_transparent_backs/78.png"),
//         include_bytes!("../sprites/color_transparent_backs/79.png"),
//         include_bytes!("../sprites/color_transparent_backs/80.png"),
//         include_bytes!("../sprites/color_transparent_backs/81.png"),
//         include_bytes!("../sprites/color_transparent_backs/82.png"),
//         include_bytes!("../sprites/color_transparent_backs/83.png"),
//         include_bytes!("../sprites/color_transparent_backs/84.png"),
//         include_bytes!("../sprites/color_transparent_backs/85.png"),
//         include_bytes!("../sprites/color_transparent_backs/86.png"),
//         include_bytes!("../sprites/color_transparent_backs/87.png"),
//         include_bytes!("../sprites/color_transparent_backs/88.png"),
//         include_bytes!("../sprites/color_transparent_backs/89.png"),
//         include_bytes!("../sprites/color_transparent_backs/90.png"),
//         include_bytes!("../sprites/color_transparent_backs/91.png"),
//         include_bytes!("../sprites/color_transparent_backs/92.png"),
//         include_bytes!("../sprites/color_transparent_backs/93.png"),
//         include_bytes!("../sprites/color_transparent_backs/94.png"),
//         include_bytes!("../sprites/color_transparent_backs/95.png"),
//         include_bytes!("../sprites/color_transparent_backs/96.png"),
//         include_bytes!("../sprites/color_transparent_backs/97.png"),
//         include_bytes!("../sprites/color_transparent_backs/98.png"),
//         include_bytes!("../sprites/color_transparent_backs/99.png"),
//         include_bytes!("../sprites/color_transparent_backs/100.png"),
//         include_bytes!("../sprites/color_transparent_backs/101.png"),
//         include_bytes!("../sprites/color_transparent_backs/102.png"),
//         include_bytes!("../sprites/color_transparent_backs/103.png"),
//         include_bytes!("../sprites/color_transparent_backs/104.png"),
//         include_bytes!("../sprites/color_transparent_backs/105.png"),
//         include_bytes!("../sprites/color_transparent_backs/106.png"),
//         include_bytes!("../sprites/color_transparent_backs/107.png"),
//         include_bytes!("../sprites/color_transparent_backs/108.png"),
//         include_bytes!("../sprites/color_transparent_backs/109.png"),
//         include_bytes!("../sprites/color_transparent_backs/110.png"),
//         include_bytes!("../sprites/color_transparent_backs/111.png"),
//         include_bytes!("../sprites/color_transparent_backs/112.png"),
//         include_bytes!("../sprites/color_transparent_backs/113.png"),
//         include_bytes!("../sprites/color_transparent_backs/114.png"),
//         include_bytes!("../sprites/color_transparent_backs/115.png"),
//         include_bytes!("../sprites/color_transparent_backs/116.png"),
//         include_bytes!("../sprites/color_transparent_backs/117.png"),
//         include_bytes!("../sprites/color_transparent_backs/118.png"),
//         include_bytes!("../sprites/color_transparent_backs/119.png"),
//         include_bytes!("../sprites/color_transparent_backs/120.png"),
//         include_bytes!("../sprites/color_transparent_backs/121.png"),
//         include_bytes!("../sprites/color_transparent_backs/122.png"),
//         include_bytes!("../sprites/color_transparent_backs/123.png"),
//         include_bytes!("../sprites/color_transparent_backs/124.png"),
//         include_bytes!("../sprites/color_transparent_backs/125.png"),
//         include_bytes!("../sprites/color_transparent_backs/126.png"),
//         include_bytes!("../sprites/color_transparent_backs/127.png"),
//         include_bytes!("../sprites/color_transparent_backs/128.png"),
//         include_bytes!("../sprites/color_transparent_backs/129.png"),
//         include_bytes!("../sprites/color_transparent_backs/130.png"),
//         include_bytes!("../sprites/color_transparent_backs/131.png"),
//         include_bytes!("../sprites/color_transparent_backs/132.png"),
//         include_bytes!("../sprites/color_transparent_backs/133.png"),
//         include_bytes!("../sprites/color_transparent_backs/134.png"),
//         include_bytes!("../sprites/color_transparent_backs/135.png"),
//         include_bytes!("../sprites/color_transparent_backs/136.png"),
//         include_bytes!("../sprites/color_transparent_backs/137.png"),
//         include_bytes!("../sprites/color_transparent_backs/138.png"),
//         include_bytes!("../sprites/color_transparent_backs/139.png"),
//         include_bytes!("../sprites/color_transparent_backs/140.png"),
//         include_bytes!("../sprites/color_transparent_backs/141.png"),
//         include_bytes!("../sprites/color_transparent_backs/142.png"),
//         include_bytes!("../sprites/color_transparent_backs/143.png"),
//         include_bytes!("../sprites/color_transparent_backs/144.png"),
//         include_bytes!("../sprites/color_transparent_backs/145.png"),
//         include_bytes!("../sprites/color_transparent_backs/146.png"),
//         include_bytes!("../sprites/color_transparent_backs/147.png"),
//         include_bytes!("../sprites/color_transparent_backs/148.png"),
//         include_bytes!("../sprites/color_transparent_backs/149.png"),
//         include_bytes!("../sprites/color_transparent_backs/150.png"),
//         include_bytes!("../sprites/color_transparent_backs/151.png"),
//     ];
//     #[rustfmt::skip]
//     pub const COLOR_TRANSPARENT_FRONTS: [&[u8]; 151] = [
//         include_bytes!("../sprites/color_transparent_fronts/1.png"),
//         include_bytes!("../sprites/color_transparent_fronts/2.png"),
//         include_bytes!("../sprites/color_transparent_fronts/3.png"),
//         include_bytes!("../sprites/color_transparent_fronts/4.png"),
//         include_bytes!("../sprites/color_transparent_fronts/5.png"),
//         include_bytes!("../sprites/color_transparent_fronts/6.png"),
//         include_bytes!("../sprites/color_transparent_fronts/7.png"),
//         include_bytes!("../sprites/color_transparent_fronts/8.png"),
//         include_bytes!("../sprites/color_transparent_fronts/9.png"),
//         include_bytes!("../sprites/color_transparent_fronts/10.png"),
//         include_bytes!("../sprites/color_transparent_fronts/11.png"),
//         include_bytes!("../sprites/color_transparent_fronts/12.png"),
//         include_bytes!("../sprites/color_transparent_fronts/13.png"),
//         include_bytes!("../sprites/color_transparent_fronts/14.png"),
//         include_bytes!("../sprites/color_transparent_fronts/15.png"),
//         include_bytes!("../sprites/color_transparent_fronts/16.png"),
//         include_bytes!("../sprites/color_transparent_fronts/17.png"),
//         include_bytes!("../sprites/color_transparent_fronts/18.png"),
//         include_bytes!("../sprites/color_transparent_fronts/19.png"),
//         include_bytes!("../sprites/color_transparent_fronts/20.png"),
//         include_bytes!("../sprites/color_transparent_fronts/21.png"),
//         include_bytes!("../sprites/color_transparent_fronts/22.png"),
//         include_bytes!("../sprites/color_transparent_fronts/23.png"),
//         include_bytes!("../sprites/color_transparent_fronts/24.png"),
//         include_bytes!("../sprites/color_transparent_fronts/25.png"),
//         include_bytes!("../sprites/color_transparent_fronts/26.png"),
//         include_bytes!("../sprites/color_transparent_fronts/27.png"),
//         include_bytes!("../sprites/color_transparent_fronts/28.png"),
//         include_bytes!("../sprites/color_transparent_fronts/29.png"),
//         include_bytes!("../sprites/color_transparent_fronts/30.png"),
//         include_bytes!("../sprites/color_transparent_fronts/31.png"),
//         include_bytes!("../sprites/color_transparent_fronts/32.png"),
//         include_bytes!("../sprites/color_transparent_fronts/33.png"),
//         include_bytes!("../sprites/color_transparent_fronts/34.png"),
//         include_bytes!("../sprites/color_transparent_fronts/35.png"),
//         include_bytes!("../sprites/color_transparent_fronts/36.png"),
//         include_bytes!("../sprites/color_transparent_fronts/37.png"),
//         include_bytes!("../sprites/color_transparent_fronts/38.png"),
//         include_bytes!("../sprites/color_transparent_fronts/39.png"),
//         include_bytes!("../sprites/color_transparent_fronts/40.png"),
//         include_bytes!("../sprites/color_transparent_fronts/41.png"),
//         include_bytes!("../sprites/color_transparent_fronts/42.png"),
//         include_bytes!("../sprites/color_transparent_fronts/43.png"),
//         include_bytes!("../sprites/color_transparent_fronts/44.png"),
//         include_bytes!("../sprites/color_transparent_fronts/45.png"),
//         include_bytes!("../sprites/color_transparent_fronts/46.png"),
//         include_bytes!("../sprites/color_transparent_fronts/47.png"),
//         include_bytes!("../sprites/color_transparent_fronts/48.png"),
//         include_bytes!("../sprites/color_transparent_fronts/49.png"),
//         include_bytes!("../sprites/color_transparent_fronts/50.png"),
//         include_bytes!("../sprites/color_transparent_fronts/51.png"),
//         include_bytes!("../sprites/color_transparent_fronts/52.png"),
//         include_bytes!("../sprites/color_transparent_fronts/53.png"),
//         include_bytes!("../sprites/color_transparent_fronts/54.png"),
//         include_bytes!("../sprites/color_transparent_fronts/55.png"),
//         include_bytes!("../sprites/color_transparent_fronts/56.png"),
//         include_bytes!("../sprites/color_transparent_fronts/57.png"),
//         include_bytes!("../sprites/color_transparent_fronts/58.png"),
//         include_bytes!("../sprites/color_transparent_fronts/59.png"),
//         include_bytes!("../sprites/color_transparent_fronts/60.png"),
//         include_bytes!("../sprites/color_transparent_fronts/61.png"),
//         include_bytes!("../sprites/color_transparent_fronts/62.png"),
//         include_bytes!("../sprites/color_transparent_fronts/63.png"),
//         include_bytes!("../sprites/color_transparent_fronts/64.png"),
//         include_bytes!("../sprites/color_transparent_fronts/65.png"),
//         include_bytes!("../sprites/color_transparent_fronts/66.png"),
//         include_bytes!("../sprites/color_transparent_fronts/67.png"),
//         include_bytes!("../sprites/color_transparent_fronts/68.png"),
//         include_bytes!("../sprites/color_transparent_fronts/69.png"),
//         include_bytes!("../sprites/color_transparent_fronts/70.png"),
//         include_bytes!("../sprites/color_transparent_fronts/71.png"),
//         include_bytes!("../sprites/color_transparent_fronts/72.png"),
//         include_bytes!("../sprites/color_transparent_fronts/73.png"),
//         include_bytes!("../sprites/color_transparent_fronts/74.png"),
//         include_bytes!("../sprites/color_transparent_fronts/75.png"),
//         include_bytes!("../sprites/color_transparent_fronts/76.png"),
//         include_bytes!("../sprites/color_transparent_fronts/77.png"),
//         include_bytes!("../sprites/color_transparent_fronts/78.png"),
//         include_bytes!("../sprites/color_transparent_fronts/79.png"),
//         include_bytes!("../sprites/color_transparent_fronts/80.png"),
//         include_bytes!("../sprites/color_transparent_fronts/81.png"),
//         include_bytes!("../sprites/color_transparent_fronts/82.png"),
//         include_bytes!("../sprites/color_transparent_fronts/83.png"),
//         include_bytes!("../sprites/color_transparent_fronts/84.png"),
//         include_bytes!("../sprites/color_transparent_fronts/85.png"),
//         include_bytes!("../sprites/color_transparent_fronts/86.png"),
//         include_bytes!("../sprites/color_transparent_fronts/87.png"),
//         include_bytes!("../sprites/color_transparent_fronts/88.png"),
//         include_bytes!("../sprites/color_transparent_fronts/89.png"),
//         include_bytes!("../sprites/color_transparent_fronts/90.png"),
//         include_bytes!("../sprites/color_transparent_fronts/91.png"),
//         include_bytes!("../sprites/color_transparent_fronts/92.png"),
//         include_bytes!("../sprites/color_transparent_fronts/93.png"),
//         include_bytes!("../sprites/color_transparent_fronts/94.png"),
//         include_bytes!("../sprites/color_transparent_fronts/95.png"),
//         include_bytes!("../sprites/color_transparent_fronts/96.png"),
//         include_bytes!("../sprites/color_transparent_fronts/97.png"),
//         include_bytes!("../sprites/color_transparent_fronts/98.png"),
//         include_bytes!("../sprites/color_transparent_fronts/99.png"),
//         include_bytes!("../sprites/color_transparent_fronts/100.png"),
//         include_bytes!("../sprites/color_transparent_fronts/101.png"),
//         include_bytes!("../sprites/color_transparent_fronts/102.png"),
//         include_bytes!("../sprites/color_transparent_fronts/103.png"),
//         include_bytes!("../sprites/color_transparent_fronts/104.png"),
//         include_bytes!("../sprites/color_transparent_fronts/105.png"),
//         include_bytes!("../sprites/color_transparent_fronts/106.png"),
//         include_bytes!("../sprites/color_transparent_fronts/107.png"),
//         include_bytes!("../sprites/color_transparent_fronts/108.png"),
//         include_bytes!("../sprites/color_transparent_fronts/109.png"),
//         include_bytes!("../sprites/color_transparent_fronts/110.png"),
//         include_bytes!("../sprites/color_transparent_fronts/111.png"),
//         include_bytes!("../sprites/color_transparent_fronts/112.png"),
//         include_bytes!("../sprites/color_transparent_fronts/113.png"),
//         include_bytes!("../sprites/color_transparent_fronts/114.png"),
//         include_bytes!("../sprites/color_transparent_fronts/115.png"),
//         include_bytes!("../sprites/color_transparent_fronts/116.png"),
//         include_bytes!("../sprites/color_transparent_fronts/117.png"),
//         include_bytes!("../sprites/color_transparent_fronts/118.png"),
//         include_bytes!("../sprites/color_transparent_fronts/119.png"),
//         include_bytes!("../sprites/color_transparent_fronts/120.png"),
//         include_bytes!("../sprites/color_transparent_fronts/121.png"),
//         include_bytes!("../sprites/color_transparent_fronts/122.png"),
//         include_bytes!("../sprites/color_transparent_fronts/123.png"),
//         include_bytes!("../sprites/color_transparent_fronts/124.png"),
//         include_bytes!("../sprites/color_transparent_fronts/125.png"),
//         include_bytes!("../sprites/color_transparent_fronts/126.png"),
//         include_bytes!("../sprites/color_transparent_fronts/127.png"),
//         include_bytes!("../sprites/color_transparent_fronts/128.png"),
//         include_bytes!("../sprites/color_transparent_fronts/129.png"),
//         include_bytes!("../sprites/color_transparent_fronts/130.png"),
//         include_bytes!("../sprites/color_transparent_fronts/131.png"),
//         include_bytes!("../sprites/color_transparent_fronts/132.png"),
//         include_bytes!("../sprites/color_transparent_fronts/133.png"),
//         include_bytes!("../sprites/color_transparent_fronts/134.png"),
//         include_bytes!("../sprites/color_transparent_fronts/135.png"),
//         include_bytes!("../sprites/color_transparent_fronts/136.png"),
//         include_bytes!("../sprites/color_transparent_fronts/137.png"),
//         include_bytes!("../sprites/color_transparent_fronts/138.png"),
//         include_bytes!("../sprites/color_transparent_fronts/139.png"),
//         include_bytes!("../sprites/color_transparent_fronts/140.png"),
//         include_bytes!("../sprites/color_transparent_fronts/141.png"),
//         include_bytes!("../sprites/color_transparent_fronts/142.png"),
//         include_bytes!("../sprites/color_transparent_fronts/143.png"),
//         include_bytes!("../sprites/color_transparent_fronts/144.png"),
//         include_bytes!("../sprites/color_transparent_fronts/145.png"),
//         include_bytes!("../sprites/color_transparent_fronts/146.png"),
//         include_bytes!("../sprites/color_transparent_fronts/147.png"),
//         include_bytes!("../sprites/color_transparent_fronts/148.png"),
//         include_bytes!("../sprites/color_transparent_fronts/149.png"),
//         include_bytes!("../sprites/color_transparent_fronts/150.png"),
//         include_bytes!("../sprites/color_transparent_fronts/151.png"),
//     ];
//     #[rustfmt::skip]
//     pub const GRAY_BACKS: [&[u8]; 151] = [
//         include_bytes!("../sprites/gray_backs/1.png"),
//         include_bytes!("../sprites/gray_backs/2.png"),
//         include_bytes!("../sprites/gray_backs/3.png"),
//         include_bytes!("../sprites/gray_backs/4.png"),
//         include_bytes!("../sprites/gray_backs/5.png"),
//         include_bytes!("../sprites/gray_backs/6.png"),
//         include_bytes!("../sprites/gray_backs/7.png"),
//         include_bytes!("../sprites/gray_backs/8.png"),
//         include_bytes!("../sprites/gray_backs/9.png"),
//         include_bytes!("../sprites/gray_backs/10.png"),
//         include_bytes!("../sprites/gray_backs/11.png"),
//         include_bytes!("../sprites/gray_backs/12.png"),
//         include_bytes!("../sprites/gray_backs/13.png"),
//         include_bytes!("../sprites/gray_backs/14.png"),
//         include_bytes!("../sprites/gray_backs/15.png"),
//         include_bytes!("../sprites/gray_backs/16.png"),
//         include_bytes!("../sprites/gray_backs/17.png"),
//         include_bytes!("../sprites/gray_backs/18.png"),
//         include_bytes!("../sprites/gray_backs/19.png"),
//         include_bytes!("../sprites/gray_backs/20.png"),
//         include_bytes!("../sprites/gray_backs/21.png"),
//         include_bytes!("../sprites/gray_backs/22.png"),
//         include_bytes!("../sprites/gray_backs/23.png"),
//         include_bytes!("../sprites/gray_backs/24.png"),
//         include_bytes!("../sprites/gray_backs/25.png"),
//         include_bytes!("../sprites/gray_backs/26.png"),
//         include_bytes!("../sprites/gray_backs/27.png"),
//         include_bytes!("../sprites/gray_backs/28.png"),
//         include_bytes!("../sprites/gray_backs/29.png"),
//         include_bytes!("../sprites/gray_backs/30.png"),
//         include_bytes!("../sprites/gray_backs/31.png"),
//         include_bytes!("../sprites/gray_backs/32.png"),
//         include_bytes!("../sprites/gray_backs/33.png"),
//         include_bytes!("../sprites/gray_backs/34.png"),
//         include_bytes!("../sprites/gray_backs/35.png"),
//         include_bytes!("../sprites/gray_backs/36.png"),
//         include_bytes!("../sprites/gray_backs/37.png"),
//         include_bytes!("../sprites/gray_backs/38.png"),
//         include_bytes!("../sprites/gray_backs/39.png"),
//         include_bytes!("../sprites/gray_backs/40.png"),
//         include_bytes!("../sprites/gray_backs/41.png"),
//         include_bytes!("../sprites/gray_backs/42.png"),
//         include_bytes!("../sprites/gray_backs/43.png"),
//         include_bytes!("../sprites/gray_backs/44.png"),
//         include_bytes!("../sprites/gray_backs/45.png"),
//         include_bytes!("../sprites/gray_backs/46.png"),
//         include_bytes!("../sprites/gray_backs/47.png"),
//         include_bytes!("../sprites/gray_backs/48.png"),
//         include_bytes!("../sprites/gray_backs/49.png"),
//         include_bytes!("../sprites/gray_backs/50.png"),
//         include_bytes!("../sprites/gray_backs/51.png"),
//         include_bytes!("../sprites/gray_backs/52.png"),
//         include_bytes!("../sprites/gray_backs/53.png"),
//         include_bytes!("../sprites/gray_backs/54.png"),
//         include_bytes!("../sprites/gray_backs/55.png"),
//         include_bytes!("../sprites/gray_backs/56.png"),
//         include_bytes!("../sprites/gray_backs/57.png"),
//         include_bytes!("../sprites/gray_backs/58.png"),
//         include_bytes!("../sprites/gray_backs/59.png"),
//         include_bytes!("../sprites/gray_backs/60.png"),
//         include_bytes!("../sprites/gray_backs/61.png"),
//         include_bytes!("../sprites/gray_backs/62.png"),
//         include_bytes!("../sprites/gray_backs/63.png"),
//         include_bytes!("../sprites/gray_backs/64.png"),
//         include_bytes!("../sprites/gray_backs/65.png"),
//         include_bytes!("../sprites/gray_backs/66.png"),
//         include_bytes!("../sprites/gray_backs/67.png"),
//         include_bytes!("../sprites/gray_backs/68.png"),
//         include_bytes!("../sprites/gray_backs/69.png"),
//         include_bytes!("../sprites/gray_backs/70.png"),
//         include_bytes!("../sprites/gray_backs/71.png"),
//         include_bytes!("../sprites/gray_backs/72.png"),
//         include_bytes!("../sprites/gray_backs/73.png"),
//         include_bytes!("../sprites/gray_backs/74.png"),
//         include_bytes!("../sprites/gray_backs/75.png"),
//         include_bytes!("../sprites/gray_backs/76.png"),
//         include_bytes!("../sprites/gray_backs/77.png"),
//         include_bytes!("../sprites/gray_backs/78.png"),
//         include_bytes!("../sprites/gray_backs/79.png"),
//         include_bytes!("../sprites/gray_backs/80.png"),
//         include_bytes!("../sprites/gray_backs/81.png"),
//         include_bytes!("../sprites/gray_backs/82.png"),
//         include_bytes!("../sprites/gray_backs/83.png"),
//         include_bytes!("../sprites/gray_backs/84.png"),
//         include_bytes!("../sprites/gray_backs/85.png"),
//         include_bytes!("../sprites/gray_backs/86.png"),
//         include_bytes!("../sprites/gray_backs/87.png"),
//         include_bytes!("../sprites/gray_backs/88.png"),
//         include_bytes!("../sprites/gray_backs/89.png"),
//         include_bytes!("../sprites/gray_backs/90.png"),
//         include_bytes!("../sprites/gray_backs/91.png"),
//         include_bytes!("../sprites/gray_backs/92.png"),
//         include_bytes!("../sprites/gray_backs/93.png"),
//         include_bytes!("../sprites/gray_backs/94.png"),
//         include_bytes!("../sprites/gray_backs/95.png"),
//         include_bytes!("../sprites/gray_backs/96.png"),
//         include_bytes!("../sprites/gray_backs/97.png"),
//         include_bytes!("../sprites/gray_backs/98.png"),
//         include_bytes!("../sprites/gray_backs/99.png"),
//         include_bytes!("../sprites/gray_backs/100.png"),
//         include_bytes!("../sprites/gray_backs/101.png"),
//         include_bytes!("../sprites/gray_backs/102.png"),
//         include_bytes!("../sprites/gray_backs/103.png"),
//         include_bytes!("../sprites/gray_backs/104.png"),
//         include_bytes!("../sprites/gray_backs/105.png"),
//         include_bytes!("../sprites/gray_backs/106.png"),
//         include_bytes!("../sprites/gray_backs/107.png"),
//         include_bytes!("../sprites/gray_backs/108.png"),
//         include_bytes!("../sprites/gray_backs/109.png"),
//         include_bytes!("../sprites/gray_backs/110.png"),
//         include_bytes!("../sprites/gray_backs/111.png"),
//         include_bytes!("../sprites/gray_backs/112.png"),
//         include_bytes!("../sprites/gray_backs/113.png"),
//         include_bytes!("../sprites/gray_backs/114.png"),
//         include_bytes!("../sprites/gray_backs/115.png"),
//         include_bytes!("../sprites/gray_backs/116.png"),
//         include_bytes!("../sprites/gray_backs/117.png"),
//         include_bytes!("../sprites/gray_backs/118.png"),
//         include_bytes!("../sprites/gray_backs/119.png"),
//         include_bytes!("../sprites/gray_backs/120.png"),
//         include_bytes!("../sprites/gray_backs/121.png"),
//         include_bytes!("../sprites/gray_backs/122.png"),
//         include_bytes!("../sprites/gray_backs/123.png"),
//         include_bytes!("../sprites/gray_backs/124.png"),
//         include_bytes!("../sprites/gray_backs/125.png"),
//         include_bytes!("../sprites/gray_backs/126.png"),
//         include_bytes!("../sprites/gray_backs/127.png"),
//         include_bytes!("../sprites/gray_backs/128.png"),
//         include_bytes!("../sprites/gray_backs/129.png"),
//         include_bytes!("../sprites/gray_backs/130.png"),
//         include_bytes!("../sprites/gray_backs/131.png"),
//         include_bytes!("../sprites/gray_backs/132.png"),
//         include_bytes!("../sprites/gray_backs/133.png"),
//         include_bytes!("../sprites/gray_backs/134.png"),
//         include_bytes!("../sprites/gray_backs/135.png"),
//         include_bytes!("../sprites/gray_backs/136.png"),
//         include_bytes!("../sprites/gray_backs/137.png"),
//         include_bytes!("../sprites/gray_backs/138.png"),
//         include_bytes!("../sprites/gray_backs/139.png"),
//         include_bytes!("../sprites/gray_backs/140.png"),
//         include_bytes!("../sprites/gray_backs/141.png"),
//         include_bytes!("../sprites/gray_backs/142.png"),
//         include_bytes!("../sprites/gray_backs/143.png"),
//         include_bytes!("../sprites/gray_backs/144.png"),
//         include_bytes!("../sprites/gray_backs/145.png"),
//         include_bytes!("../sprites/gray_backs/146.png"),
//         include_bytes!("../sprites/gray_backs/147.png"),
//         include_bytes!("../sprites/gray_backs/148.png"),
//         include_bytes!("../sprites/gray_backs/149.png"),
//         include_bytes!("../sprites/gray_backs/150.png"),
//         include_bytes!("../sprites/gray_backs/151.png"),
//     ];
//     #[rustfmt::skip]
//     pub const GRAY_FRONTS: [&[u8]; 151] = [
//         include_bytes!("../sprites/gray_fronts/1.png"),
//         include_bytes!("../sprites/gray_fronts/2.png"),
//         include_bytes!("../sprites/gray_fronts/3.png"),
//         include_bytes!("../sprites/gray_fronts/4.png"),
//         include_bytes!("../sprites/gray_fronts/5.png"),
//         include_bytes!("../sprites/gray_fronts/6.png"),
//         include_bytes!("../sprites/gray_fronts/7.png"),
//         include_bytes!("../sprites/gray_fronts/8.png"),
//         include_bytes!("../sprites/gray_fronts/9.png"),
//         include_bytes!("../sprites/gray_fronts/10.png"),
//         include_bytes!("../sprites/gray_fronts/11.png"),
//         include_bytes!("../sprites/gray_fronts/12.png"),
//         include_bytes!("../sprites/gray_fronts/13.png"),
//         include_bytes!("../sprites/gray_fronts/14.png"),
//         include_bytes!("../sprites/gray_fronts/15.png"),
//         include_bytes!("../sprites/gray_fronts/16.png"),
//         include_bytes!("../sprites/gray_fronts/17.png"),
//         include_bytes!("../sprites/gray_fronts/18.png"),
//         include_bytes!("../sprites/gray_fronts/19.png"),
//         include_bytes!("../sprites/gray_fronts/20.png"),
//         include_bytes!("../sprites/gray_fronts/21.png"),
//         include_bytes!("../sprites/gray_fronts/22.png"),
//         include_bytes!("../sprites/gray_fronts/23.png"),
//         include_bytes!("../sprites/gray_fronts/24.png"),
//         include_bytes!("../sprites/gray_fronts/25.png"),
//         include_bytes!("../sprites/gray_fronts/26.png"),
//         include_bytes!("../sprites/gray_fronts/27.png"),
//         include_bytes!("../sprites/gray_fronts/28.png"),
//         include_bytes!("../sprites/gray_fronts/29.png"),
//         include_bytes!("../sprites/gray_fronts/30.png"),
//         include_bytes!("../sprites/gray_fronts/31.png"),
//         include_bytes!("../sprites/gray_fronts/32.png"),
//         include_bytes!("../sprites/gray_fronts/33.png"),
//         include_bytes!("../sprites/gray_fronts/34.png"),
//         include_bytes!("../sprites/gray_fronts/35.png"),
//         include_bytes!("../sprites/gray_fronts/36.png"),
//         include_bytes!("../sprites/gray_fronts/37.png"),
//         include_bytes!("../sprites/gray_fronts/38.png"),
//         include_bytes!("../sprites/gray_fronts/39.png"),
//         include_bytes!("../sprites/gray_fronts/40.png"),
//         include_bytes!("../sprites/gray_fronts/41.png"),
//         include_bytes!("../sprites/gray_fronts/42.png"),
//         include_bytes!("../sprites/gray_fronts/43.png"),
//         include_bytes!("../sprites/gray_fronts/44.png"),
//         include_bytes!("../sprites/gray_fronts/45.png"),
//         include_bytes!("../sprites/gray_fronts/46.png"),
//         include_bytes!("../sprites/gray_fronts/47.png"),
//         include_bytes!("../sprites/gray_fronts/48.png"),
//         include_bytes!("../sprites/gray_fronts/49.png"),
//         include_bytes!("../sprites/gray_fronts/50.png"),
//         include_bytes!("../sprites/gray_fronts/51.png"),
//         include_bytes!("../sprites/gray_fronts/52.png"),
//         include_bytes!("../sprites/gray_fronts/53.png"),
//         include_bytes!("../sprites/gray_fronts/54.png"),
//         include_bytes!("../sprites/gray_fronts/55.png"),
//         include_bytes!("../sprites/gray_fronts/56.png"),
//         include_bytes!("../sprites/gray_fronts/57.png"),
//         include_bytes!("../sprites/gray_fronts/58.png"),
//         include_bytes!("../sprites/gray_fronts/59.png"),
//         include_bytes!("../sprites/gray_fronts/60.png"),
//         include_bytes!("../sprites/gray_fronts/61.png"),
//         include_bytes!("../sprites/gray_fronts/62.png"),
//         include_bytes!("../sprites/gray_fronts/63.png"),
//         include_bytes!("../sprites/gray_fronts/64.png"),
//         include_bytes!("../sprites/gray_fronts/65.png"),
//         include_bytes!("../sprites/gray_fronts/66.png"),
//         include_bytes!("../sprites/gray_fronts/67.png"),
//         include_bytes!("../sprites/gray_fronts/68.png"),
//         include_bytes!("../sprites/gray_fronts/69.png"),
//         include_bytes!("../sprites/gray_fronts/70.png"),
//         include_bytes!("../sprites/gray_fronts/71.png"),
//         include_bytes!("../sprites/gray_fronts/72.png"),
//         include_bytes!("../sprites/gray_fronts/73.png"),
//         include_bytes!("../sprites/gray_fronts/74.png"),
//         include_bytes!("../sprites/gray_fronts/75.png"),
//         include_bytes!("../sprites/gray_fronts/76.png"),
//         include_bytes!("../sprites/gray_fronts/77.png"),
//         include_bytes!("../sprites/gray_fronts/78.png"),
//         include_bytes!("../sprites/gray_fronts/79.png"),
//         include_bytes!("../sprites/gray_fronts/80.png"),
//         include_bytes!("../sprites/gray_fronts/81.png"),
//         include_bytes!("../sprites/gray_fronts/82.png"),
//         include_bytes!("../sprites/gray_fronts/83.png"),
//         include_bytes!("../sprites/gray_fronts/84.png"),
//         include_bytes!("../sprites/gray_fronts/85.png"),
//         include_bytes!("../sprites/gray_fronts/86.png"),
//         include_bytes!("../sprites/gray_fronts/87.png"),
//         include_bytes!("../sprites/gray_fronts/88.png"),
//         include_bytes!("../sprites/gray_fronts/89.png"),
//         include_bytes!("../sprites/gray_fronts/90.png"),
//         include_bytes!("../sprites/gray_fronts/91.png"),
//         include_bytes!("../sprites/gray_fronts/92.png"),
//         include_bytes!("../sprites/gray_fronts/93.png"),
//         include_bytes!("../sprites/gray_fronts/94.png"),
//         include_bytes!("../sprites/gray_fronts/95.png"),
//         include_bytes!("../sprites/gray_fronts/96.png"),
//         include_bytes!("../sprites/gray_fronts/97.png"),
//         include_bytes!("../sprites/gray_fronts/98.png"),
//         include_bytes!("../sprites/gray_fronts/99.png"),
//         include_bytes!("../sprites/gray_fronts/100.png"),
//         include_bytes!("../sprites/gray_fronts/101.png"),
//         include_bytes!("../sprites/gray_fronts/102.png"),
//         include_bytes!("../sprites/gray_fronts/103.png"),
//         include_bytes!("../sprites/gray_fronts/104.png"),
//         include_bytes!("../sprites/gray_fronts/105.png"),
//         include_bytes!("../sprites/gray_fronts/106.png"),
//         include_bytes!("../sprites/gray_fronts/107.png"),
//         include_bytes!("../sprites/gray_fronts/108.png"),
//         include_bytes!("../sprites/gray_fronts/109.png"),
//         include_bytes!("../sprites/gray_fronts/110.png"),
//         include_bytes!("../sprites/gray_fronts/111.png"),
//         include_bytes!("../sprites/gray_fronts/112.png"),
//         include_bytes!("../sprites/gray_fronts/113.png"),
//         include_bytes!("../sprites/gray_fronts/114.png"),
//         include_bytes!("../sprites/gray_fronts/115.png"),
//         include_bytes!("../sprites/gray_fronts/116.png"),
//         include_bytes!("../sprites/gray_fronts/117.png"),
//         include_bytes!("../sprites/gray_fronts/118.png"),
//         include_bytes!("../sprites/gray_fronts/119.png"),
//         include_bytes!("../sprites/gray_fronts/120.png"),
//         include_bytes!("../sprites/gray_fronts/121.png"),
//         include_bytes!("../sprites/gray_fronts/122.png"),
//         include_bytes!("../sprites/gray_fronts/123.png"),
//         include_bytes!("../sprites/gray_fronts/124.png"),
//         include_bytes!("../sprites/gray_fronts/125.png"),
//         include_bytes!("../sprites/gray_fronts/126.png"),
//         include_bytes!("../sprites/gray_fronts/127.png"),
//         include_bytes!("../sprites/gray_fronts/128.png"),
//         include_bytes!("../sprites/gray_fronts/129.png"),
//         include_bytes!("../sprites/gray_fronts/130.png"),
//         include_bytes!("../sprites/gray_fronts/131.png"),
//         include_bytes!("../sprites/gray_fronts/132.png"),
//         include_bytes!("../sprites/gray_fronts/133.png"),
//         include_bytes!("../sprites/gray_fronts/134.png"),
//         include_bytes!("../sprites/gray_fronts/135.png"),
//         include_bytes!("../sprites/gray_fronts/136.png"),
//         include_bytes!("../sprites/gray_fronts/137.png"),
//         include_bytes!("../sprites/gray_fronts/138.png"),
//         include_bytes!("../sprites/gray_fronts/139.png"),
//         include_bytes!("../sprites/gray_fronts/140.png"),
//         include_bytes!("../sprites/gray_fronts/141.png"),
//         include_bytes!("../sprites/gray_fronts/142.png"),
//         include_bytes!("../sprites/gray_fronts/143.png"),
//         include_bytes!("../sprites/gray_fronts/144.png"),
//         include_bytes!("../sprites/gray_fronts/145.png"),
//         include_bytes!("../sprites/gray_fronts/146.png"),
//         include_bytes!("../sprites/gray_fronts/147.png"),
//         include_bytes!("../sprites/gray_fronts/148.png"),
//         include_bytes!("../sprites/gray_fronts/149.png"),
//         include_bytes!("../sprites/gray_fronts/150.png"),
//         include_bytes!("../sprites/gray_fronts/151.png"),
//     ];

//     /// Set of all colors used in gen 1 sprites
//     pub const COLORS: [[u8; 3]; 22] = [
//         [25, 16, 16],
//         [74, 165, 90],
//         [90, 123, 189],
//         [115, 156, 206],
//         [123, 123, 148],
//         [132, 115, 156],
//         [148, 165, 222],
//         [165, 214, 132],
//         [173, 115, 74],
//         [173, 123, 189],
//         [173, 206, 239],
//         [214, 82, 49],
//         [214, 165, 0],
//         [214, 173, 181],
//         [222, 181, 197],
//         [230, 123, 173],
//         [230, 165, 123],
//         [247, 181, 140],
//         [247, 181, 197],
//         [255, 165, 82],
//         [255, 230, 115],
//         [255, 255, 255],
//     ];
// }

// /// Thresholds for Pokemon Sprites. These were picked by hand by looking at each sprite with every threshold.
// const THRESHOLDS: [u8; 151] = [
//     144, 144, 144, 144, 144, 144, 160, 144, 144, 32, 32, 32, 192, 128, 192, 112, 128, 128, 176,
//     192, 128, 112, 176, 144, 192, 144, 128, 128, 128, 128, 128, 128, 144, 144, 192, 192, 112, 192,
//     192, 192, 144, 80, 192, 32, 32, 128, 128, 32, 128, 144, 128, 192, 192, 192, 192, 160, 144, 128,
//     128, 32, 128, 128, 160, 192, 192, 128, 128, 128, 144, 144, 144, 160, 192, 128, 112, 112, 144,
//     144, 192, 192, 128, 128, 128, 128, 128, 192, 160, 144, 144, 128, 176, 192, 176, 144, 112, 192,
//     192, 128, 96, 192, 160, 192, 192, 128, 128, 64, 128, 192, 176, 128, 112, 128, 192, 128, 128,
//     192, 192, 128, 128, 128, 128, 192, 128, 112, 128, 128, 128, 112, 176, 128, 192, 144, 144, 192,
//     192, 144, 144, 128, 112, 112, 160, 128, 192, 128, 176, 144, 112, 128, 128, 192, 128,
// ];

// fn arr_to_sprites_iter(arr: &[&[u8]; 151]) -> impl Iterator<Item = Sprite> {
//     arr.iter()
//         .zip(THRESHOLDS)
//         .map(|(buf, threshold)| Sprite::try_from_bytes(buf, threshold).unwrap())
// }

// /// Thin wrapper around a Pokemon's Sprite (a PNG).
// /// We store the image as a `image::DynamicImage` for displaying with `braille_img` later.
// pub struct Sprite {
//     img: DynamicImage,
//     cfg: Config,
// }

// impl Sprite {
//     #[must_use]
//     pub fn new(img: DynamicImage, threshold: u8) -> Self {
//         Self {
//             cfg: Config {
//                 width: img.width() / 2,
//                 threshold,
//                 invert: true,
//                 dither: DitherMode::None,
//             },
//             img,
//         }
//     }

//     #[must_use]
//     pub const fn with_config(mut self, cfg: Config) -> Self {
//         self.cfg = cfg;
//         self
//     }

//     pub const fn config_mut(&mut self) -> &mut Config {
//         &mut self.cfg
//     }

//     #[must_use]
//     pub fn width(&self) -> u32 {
//         self.img.width()
//     }

//     #[must_use]
//     pub fn height(&self) -> u32 {
//         self.img.height()
//     }

//     /// Tries interpreting a slice of bytes as an image.
//     /// ## Errors
//     /// Returns an `ImageError` if the interpretation fails.
//     pub fn try_from_bytes(buf: &[u8], threshold: u8) -> ImageResult<Self> {
//         let img = load_from_memory_with_format(buf, ImageFormat::Png)?;
//         Ok(Self::new(img, threshold))
//     }

//     /// Returns a Pokemon's color front sprite given its `PokedexNumber`.
//     #[allow(clippy::missing_errors_doc)]
//     pub fn color_front(index: PokédexNumber, threshold: u8) -> ImageResult<Self> {
//         Self::try_from_bytes(sprites::raw::COLOR_FRONTS[index], threshold)
//     }

//     pub fn color_fronts_iter() -> impl Iterator<Item = Self> {
//         arr_to_sprites_iter(&raw::COLOR_FRONTS)
//     }

//     /// Returns a Pokemon's gray front sprite given its `PokedexNumber`.
//     #[allow(clippy::missing_errors_doc)]
//     pub fn gray_front(index: PokédexNumber, threshold: u8) -> ImageResult<Self> {
//         Self::try_from_bytes(raw::GRAY_FRONTS[index], threshold)
//     }

//     pub fn gray_fronts_iter() -> impl Iterator<Item = Self> {
//         arr_to_sprites_iter(&raw::GRAY_FRONTS)
//     }

//     /// Returns a Pokemon's color back sprite given its `PokedexNumber`.
//     #[allow(clippy::missing_errors_doc)]
//     pub fn color_back(index: PokédexNumber, threshold: u8) -> ImageResult<Self> {
//         Self::try_from_bytes(raw::COLOR_BACKS[index], threshold)
//     }

//     pub fn color_backs_iter() -> impl Iterator<Item = Self> {
//         arr_to_sprites_iter(&raw::COLOR_BACKS)
//     }

//     /// Returns a Pokemon's color transparent front sprite given its `PokedexNumber`.
//     #[allow(clippy::missing_errors_doc)]
//     pub fn color_transparent_front(index: PokédexNumber, threshold: u8) -> ImageResult<Self> {
//         Self::try_from_bytes(raw::COLOR_TRANSPARENT_FRONTS[index], threshold)
//     }

//     pub fn color_transparent_fronts_iter() -> impl Iterator<Item = Self> {
//         arr_to_sprites_iter(&raw::COLOR_TRANSPARENT_FRONTS)
//     }

//     /// Returns a Pokemon's color transparent back sprite given its `PokedexNumber`.
//     #[allow(clippy::missing_errors_doc)]
//     pub fn color_transparent_back(index: PokédexNumber, threshold: u8) -> ImageResult<Self> {
//         Self::try_from_bytes(raw::COLOR_TRANSPARENT_BACKS[index], threshold)
//     }

//     pub fn color_tranparent_backs_iter() -> impl Iterator<Item = Self> {
//         arr_to_sprites_iter(&raw::COLOR_TRANSPARENT_BACKS)
//     }

//     /// Returns a Pokemon's gray back sprite given its `PokedexNumber`.
//     #[allow(clippy::missing_errors_doc)]
//     pub fn gray_back(index: PokédexNumber, threshold: u8) -> ImageResult<Self> {
//         Self::try_from_bytes(raw::GRAY_BACKS[index], threshold)
//     }

//     pub fn gray_backs_iter() -> impl Iterator<Item = Self> {
//         arr_to_sprites_iter(&raw::GRAY_BACKS)
//     }

//     /// Prints this `Sprite` beside another `Sprite`.
//     /// ## Errors
//     /// If a `std::fmt::Error` occurs when writing to the output string, it is returned.
//     pub fn print_besides(&self, other: &Self, spacing: usize) -> Result<()> {
//         println!(
//             "{}",
//             side_by_side_strings(&self.to_string(), &other.to_string(), spacing)?
//         );
//         Ok(())
//     }
// }

// impl std::fmt::Display for Sprite {
//     fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
//         write!(f, "{}", braille_img::convert(&self.img, &self.cfg))
//     }
// }

#[rustfmt::skip]
pub static SPRITE_STRINGS: [&str; 151] = [
    "⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⡿⠿⢟⡵⡙⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⡿⣫⢭⣒⣮⣾⡿⠁⡇⢿⣿⣿⣿⣿
⣿⣿⡿⣛⡻⡏⠀⠁⢙⣭⡍⠁⠀⢸⣿⡀⠙⣿⣿⣿
⣿⣿⡧⣻⣷⣾⠟⣻⠎⠋⠀⠀⠠⣿⡿⠁⢸⢸⣿⣿
⣿⡿⡘⡕⣹⣿⣿⡁⢲⡄⠀⠀⠀⠀⠀⣠⠞⣸⣿⣿
⡿⢕⣭⣉⢉⣉⣉⡉⣴⣶⣄⠀⠀⠀⠀⢠⣾⣿⣿⣿
⣿⣮⣛⠿⠂⠲⣶⣶⣝⡻⠋⠀⢀⣶⣤⡀⠹⣿⣿⣿
⣿⣿⣿⣿⣿⡸⣶⣭⡉⠀⠀⡀⠺⣿⣿⠇⠀⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣶⣭⣤⡀⢀⣼⣶⣄⠀⢀⣼⣿⣿⣿",
    "⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⡿⠿⢿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⢟⣭⣶⣾⣿⡰⠊⠙⢿⣿⣿⣿
⣿⣿⣿⣿⡿⣛⢿⣿⣿⣿⣿⠃⠈⠛⢿⣿⣿⣷⡄⣴⡎⣿⣿⣿
⣿⣿⣿⣿⣧⢘⣣⣭⣭⡭⣩⣖⡊⠀⠀⠉⠉⢁⣼⠿⢣⣿⣿⣿
⣿⣿⣿⣿⢡⠙⣷⣿⠫⠋⡉⣿⣿⡆⠀⠀⠀⠀⠀⢠⣿⣿⣿⣿
⣿⣿⣿⣇⠿⠖⣿⣻⡶⠶⢟⣛⣽⣿⣦⣀⠀⣠⡲⣖⣬⡻⣿⣿
⣿⣿⣿⣿⣷⡍⠒⠲⠾⣿⣿⡦⣠⣿⣟⡁⠀⠱⣚⡮⡻⣵⡝⣻
⣿⣿⣿⣟⠍⣦⡄⠰⣿⣿⣿⢘⠿⢟⡻⣃⡀⠀⠈⢞⢝⠜⡪⣿
⣿⣿⣿⣿⣮⡢⣊⣀⠙⢿⣿⣷⠎⣵⣾⣿⣿⢓⡄⢸⣿⣿⣶⣿
⣿⣿⣿⣿⣿⣧⡻⠋⣳⡀⠉⡀⠀⠻⣿⣿⣿⠟⢁⣼⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣯⣪⣒⣔⣼⣿⣯⣒⣌⣒⣕⣢⣿⣿⣿⣿⣿⣿",
    "⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⡿⣛⣭⡭⢭⣛⢿⡿⣛⣭⣭⣭⣛⢿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⠿⣛⣫⡭⠥⣬⣭⣙⡲⠞⠏⠗⠺⠹⠳⢞⣋⣭⣥⠬⢭⣝⣛⠿⣿
⣿⣿⢱⡟⠙⣿⣷⡶⠿⣋⣀⣉⠾⢤⣴⣦⡤⠷⣉⣀⣙⠿⢶⣾⣿⠋⢻⣎
⣿⣿⣧⣻⣛⢍⣵⢾⣿⣋⣙⡿⢟⠓⠉⠉⠚⡻⢿⣋⣙⣿⡷⣮⡩⣛⣟⣼
⣿⣿⣿⣿⣷⣝⡋⠿⣿⣿⠫⠾⢃⣀⢀⠀⡀⡘⣷⡝⣿⣿⠿⣙⣫⣾⣿⣿
⣿⣿⡿⠟⠋⠈⢁⣒⡮⠖⡭⠶⠄⠈⠉⢛⣛⡥⠁⠈⠰⢶⠿⣿⣿⣿⣿⣿
⣿⣏⠀⠀⢶⣄⣩⠀⠀⠀⢀⠀⣠⡴⢦⠀⠀⠀⠀⢨⣭⣓⣋⠖⠈⠙⠻⣿
⣿⣿⡿⡢⢾⣿⡿⠛⣲⣿⡿⠭⢻⣷⣶⡇⠀⠀⠀⠀⠈⠉⠀⠀⠀⠀⠀⢹
⣿⡟⣼⣸⣀⡿⣿⢿⣿⣣⣈⣟⣼⣿⣍⣡⡀⠀⠀⠀⢀⡀⠀⢀⣠⣀⣄⣼
⣿⣷⣝⢩⠋⠉⠉⠉⠙⠫⡭⠉⠀⠀⠉⠉⠀⠀⠀⢠⣾⣿⡅⠀⢻⣿⣿⣿
⣿⣿⡇⣇⢆⠀⡐⠲⠿⠶⡀⠀⠐⠀⠀⠀⠀⠀⢴⣿⣿⣿⠃⠀⢀⣿⣿⣿
⣿⣿⣿⣜⠷⠉⠒⠒⠒⡒⠒⠉⢁⣴⠶⠀⠀⠀⠀⠈⠉⠁⠀⠀⢾⣿⣿⣿
⣿⣿⣿⣿⣮⣥⣬⣵⣾⣷⣭⣮⣤⣒⣠⣒⣴⣾⣿⣮⣵⣤⣴⣭⣾⣿⣿⣿",
    "⣿⣿⣿⢟⣯⣭⣽⣛⢿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⠣⣿⣿⣿⡿⢻⡅⢻⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⡀⢙⣿⣟⡠⠀⠀⠘⣿⣿⣿⣿⣯⠻⣿⣿⣿⣿
⣿⣿⡸⣿⣿⣿⢏⠆⠀⠀⠹⣿⣿⣿⣿⡆⠘⣿⣿⣿
⣿⣿⣿⣮⣭⡅⣁⣤⢊⣷⡄⠙⣿⣿⣿⣿⠀⠘⣿⣿
⣿⣿⣿⢟⣫⢸⡿⣱⣿⡿⢁⣴⣮⢻⡿⠋⠀⢠⣿⣿
⣿⣿⣇⠫⢟⡸⣧⣑⣩⡆⣾⣿⣿⡇⠀⠀⣠⣿⣿⣿
⣿⣿⣿⣿⣿⣷⣝⢿⣿⣿⣝⢿⡿⢁⣤⣾⣿⣿⣿⣿
⣿⣿⣿⣿⣿⡿⢟⣥⡈⠩⣵⡆⣶⣄⠙⢿⣿⣿⣿⣿
⣿⣿⣿⣿⣏⠞⠿⠫⢁⣠⣿⣷⡹⠝⠇⠀⣹⣿⣿⣿",
    "⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⡿⢿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⡿⢟⣛⣵⠊⣸⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⡏⣾⣿⣿⡿⠷⠈⢿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⢈⣿⣟⠏⠐⠇⠀⢸⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⡿⣿⣿⣿⠱⣾⣿⣿⡿⠀⠀⠀⠀⠀⢀⣤⣉⡙⠻⢿⣿⣿
⣿⣿⠇⢹⣿⣿⣮⣛⠚⠋⠁⢀⣴⣿⠷⣠⡄⠙⠻⣿⠿⠀⡈⠻
⣿⣿⠀⠈⣿⣿⣿⣿⡀⠀⣤⣄⣉⣁⡀⠈⢞⡸⣷⣤⡰⡜⢇⣵
⣿⣿⡰⣇⠈⠛⠿⣿⡷⢀⢙⠻⠿⠿⢛⠀⠉⠀⠙⢿⣿⣾⣿⣿
⣿⣿⣷⡹⣷⡄⠀⠀⣴⣿⣿⡻⠿⠿⠋⣠⣶⣶⣤⠈⢿⣿⣿⣿
⣿⣿⣿⣿⣮⡛⠀⠀⢻⣿⠋⠀⠀⠀⠘⣿⣿⣿⡿⠃⠈⢿⣿⣿
⣿⣿⣿⣿⣿⣿⣷⣦⠄⠀⠀⠀⠀⢠⣶⣮⣍⠉⠀⠀⠀⠘⢿⣿
⣿⣿⣿⣿⣿⣿⣿⣷⣥⣒⣢⣒⣰⣿⣿⣿⣕⣂⠤⢄⠴⣢⣾⣿",
    "⣿⣿⣿⣿⣿⣿⣿⣿⡿⣛⡻⠿⢿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⡿⣱⢹⣿⣿⣿⣿⣿⣮⠛⠁⠀⠀⠉⠛⢿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⢣⡆⠈⢿⣿⣿⡏⡎⣿⠀⠀⠀⠀⠀⠀⠀⠈⠻⣿⣿⣿⣿⣿⣿⣿⣿⣿
⡟⣌⢤⡀⠘⠋⠁⠀⡇⠀⠀⢠⣶⣿⣿⣦⡀⡀⠀⠈⠻⣿⣿⣿⣿⣿⣿⣿
⡇⡟⠀⠙⢆⢠⣶⣦⣧⠀⠰⣷⣝⢿⣿⣿⣿⡜⣆⠀⠀⠘⣿⣿⣿⢹⣿⣿
⠇⠀⠀⠰⣾⣿⣿⣿⡟⠡⡆⣿⣿⣷⢮⣝⢿⣿⡜⡄⠀⠀⠘⣿⠃⢸⣿⣿
⠀⢰⡇⣇⢭⠛⢿⡘⠀⠀⠁⣿⣿⣿⣎⢿⣷⡝⢷⢹⡄⠀⠀⠉⠀⢸⣿⣿
⠀⢸⣇⢿⣷⣕⢿⣿⣿⡶⠀⢻⣿⣿⡟⣼⣿⣷⠈⠊⠀⠀⣀⡴⠃⣼⣿⣿
⠀⢸⣿⡸⣿⠏⠈⠷⠽⢗⣠⡾⣛⢭⣾⡛⠛⠁⠀⠀⠐⠚⠋⠁⢰⣿⣿⣿
⡆⠘⡿⠓⣩⡆⠀⢀⣾⣿⣿⣧⡋⣶⢩⡍⣠⣶⣤⡀⠀⠀⠀⢀⣿⣿⣿⣿
⣿⣦⣸⠠⢈⠀⠀⠸⣿⣿⣿⣿⣿⣶⡗⣼⣿⣿⣿⣿⣆⠀⢠⣿⣿⣿⣿⣿
⣿⣿⣿⣷⡌⣶⣧⡀⠙⢿⣿⣿⣿⣿⣧⠻⣿⣿⣿⣿⡿⠄⢸⣿⣿⣿⣿⣿
⣿⣿⣿⣿⡿⠮⠻⠿⡦⠀⠉⠛⢛⣋⣁⣤⣦⣍⢡⣿⣶⡄⠈⠻⢿⣿⣿⣿
⣿⣿⣿⣏⠖⠬⠭⠻⠀⠀⣠⣴⣿⣿⣿⣿⣿⣿⡱⠶⢍⠶⠄⡻⠦⣹⣿⣿",
    "⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⠿⠿⠿⢿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⢫⣾⣿⣿⣿⣷⡝⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⡇⡏⠻⠿⢿⠙⡿⢛⢸⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣷⡹⣍⠉⢉⣽⡿⢫⣶⡝⣿⣿⣿⣿⣿⣿⣿⣿
⣿⡿⣛⡍⣂⣀⢀⣀⣄⠈⢩⡔⠝⣿⣿⣿⣿⣿⣿⣿
⣿⣷⠭⠄⣭⣶⢱⣮⣭⡄⠀⡇⣾⢸⢟⡵⠶⣝⢿⣿
⣿⣇⢿⡷⠀⣶⢱⣶⡮⠁⠀⡃⠎⢮⣎⢾⡻⢎⢎⣿
⣿⣿⣷⣤⣴⣬⣬⣍⢴⣦⠀⢀⢰⣿⢟⣥⣤⣵⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣜⣛⣣⣿⣷⣶⣿⣿⣿⣿⣿⣿",
    "⣿⣿⣿⣿⣿⣿⡿⣛⢻⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⡟⣼⣿⢸⣿⣿⣿⣿⣿⢟⣫⣵⡖⣼⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⡱⣫⣵⣶⣶⣾⣭⢟⣵⣿⣿⢟⣼⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⡟⣬⡻⣿⣿⡿⣫⣽⣜⡻⣿⢣⣿⣿⣿⣿⣿⣿⣿⣿
⣿⢟⣭⣶⡜⢽⣌⣿⣿⣏⣼⣿⣙⡇⣶⡿⢟⣛⡻⣿⣿⣿⣿⣿
⡇⣿⣽⢿⣷⢕⢭⣛⣛⣋⢍⡾⠛⣀⡠⣾⣿⣿⣿⡎⣿⣿⣿⣿
⣿⡮⣱⡿⣱⣿⡷⠉⢉⣩⣥⣴⡸⣿⡿⣈⠿⠿⢟⣵⣿⣿⣿⣿
⡿⣱⣿⡇⣛⡋⣼⣿⣶⣭⣛⢯⣶⡕⣾⣿⡎⣿⣿⣿⣿⣿⣿⣿
⣇⢿⣿⣧⢻⣷⠙⢿⣿⣿⣿⠇⡿⡃⣛⣭⢸⣿⣿⣿⣿⣿⣿⣿
⣿⣮⣛⠿⠧⢁⣤⣄⠈⢭⣵⣶⣾⠃⠟⣡⣤⣝⢿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⢏⣾⣿⣿⡷⣠⣭⣭⣵⣶⣬⣛⣛⣛⣼⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣮⣭⣭⣭⣾⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿",
    "⣿⣿⣿⣿⣿⣿⣿⡿⣛⢿⡿⠿⠿⠿⢿⣿⣿⣿⠿⢿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⡇⢡⣶⡟⡿⢛⣭⡁⣌⣫⣶⠿⠓⣹⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⡿⠻⢟⡨⣴⣿⣛⣦⣥⣬⣵⣿⣿⣅⢠⣶⢎⡵⠒⠩⡻⣿⣿⣿
⣿⣿⣿⣹⣄⡄⣿⣿⢿⣛⣛⣻⠿⣿⣿⣿⡝⣿⠀⢩⣾⣿⣦⣴⠇⠻⣿⣿
⣿⣿⣿⣷⢙⢿⣮⡑⣿⣿⣿⣿⣿⣷⣮⣭⠞⣵⢰⣝⠿⢿⠟⢁⣴⣿⡽⣿
⣿⣿⣿⢇⣿⢗⣩⣤⣌⣙⠛⠛⠛⠛⠉⠀⣰⣿⣦⡙⠋⠀⢀⣾⣿⣿⣿⢻
⣿⣿⡿⡘⢵⣿⣿⣿⣿⣿⣿⣿⣿⣿⢆⣾⡿⢛⢫⣭⣅⠀⣾⣿⣿⣿⣿⢸
⣿⢫⡞⣴⣷⣾⣝⣛⣛⣛⣛⣻⣭⣵⡸⠋⣴⣿⡷⣙⡛⠀⠻⣿⡿⠟⣡⢻
⣟⣯⡅⣝⠿⣿⣿⣿⣿⣿⣿⣿⣿⠿⠟⠘⢿⡟⣾⣿⣿⣷⢀⣀⢤⣾⣿⢸
⣿⣨⢇⢻⣿⣶⣭⣭⣭⣿⣯⣵⡾⣛⣥⡀⣷⣥⣻⠿⢟⡋⠶⣩⣾⡿⣣⣿
⣿⣷⡏⡀⠻⣿⣿⣿⣿⣿⣿⢏⣾⣿⣿⣇⢿⣿⣿⣿⡎⠱⠿⠛⣭⢢⣿⣿
⣿⣿⣿⡜⣷⣮⣙⡻⠿⠿⠛⠸⣿⣿⣿⣿⣮⡻⢿⣿⣿⠀⡠⢞⣵⣿⣿⣿
⣿⣿⡫⢾⣮⡛⣭⣍⢀⣶⣶⣶⣮⡝⣛⢛⡋⠤⢤⡉⠁⠰⣾⣿⣿⣿⣿⣿
⣿⣿⣿⣷⣶⣶⣮⣽⣿⣿⣿⣿⣿⣮⣭⣥⡺⠿⢗⣤⣛⣛⣼⣿⣿⣿⣿⣿",
    "⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⠿⣛⣛⣛⡻⢿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⡰⡱⡿⡫⣖⡬⢟⣷⡝⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣀⢎⣊⡺⣜⠤⢜⣼⢃⡜⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣧⢫⣭⡝⠎⠛⢫⣷⡿⣱⣿⣟⣻⣿⣿⣿
⣿⣿⣿⣿⣿⣷⢢⡌⣼⡗⣤⢩⡎⣿⣿⣸⣇⣿⣿⣿
⣿⣿⣿⣿⣿⣿⡷⣊⢿⢟⡑⣫⡾⡸⡟⣵⢸⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣷⣭⣮⣌⣑⡫⠾⡫⢞⣰⣿⣿⣿⣿",
    "⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⡏⣶⣭⣛⢿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⠃⢿⣿⠟⡕⢺⠝⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣄⠗⣕⢿⣮⣽⣾⣷⣯⣻⢿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⠘⢿⢗⣵⣿⣿⣿⢻⣾⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⡆⣦⢸⣿⣿⣿⣿⢸⣿⣿⣿⣿
⣿⣿⣿⣿⠿⣿⣿⣿⠇⣡⣿⣿⣿⣿⣟⣿⣿⣿⣿⣿
⣿⣿⣿⣇⢿⣦⢄⣴⣧⡻⣿⣿⣿⢟⣾⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣮⣛⣜⠿⠿⠷⣽⣻⣵⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿",
    "⣿⣿⣿⣿⠿⢿⣿⣿⠿⠻⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣥⣤⣶⢫⠀⢠⡴⣪⢿⣿⣿⣿⣿⣿⣿⡿⠿⠛⠋⠉⠙⠻⣿⣿⣿
⣿⣿⣿⣿⣿⠃⣤⣇⢟⡁⣿⢸⣿⣿⡿⣻⣽⣶⣿⡿⣫⣷⡦⠀⠀⠘⣿⣿
⡿⠋⣩⣽⡯⠰⣿⣿⣎⢿⡜⣾⡿⣫⣾⣿⣿⠿⠛⠑⠻⣵⣾⣿⡆⠀⠸⣿
⣷⣾⣿⣿⣇⣿⣮⡟⠋⢰⠁⠋⢾⣿⡿⣫⣶⣾⣿⡇⣠⣭⣭⣉⠀⠀⠀⣿
⣿⣿⣿⣿⣿⡜⣵⠁⠀⢰⣿⢗⠄⠱⣾⡿⠿⢟⣫⣬⣝⡻⢿⣿⡇⠀⠀⢸
⣿⣿⣿⣿⣿⣌⢊⣤⣤⣄⠑⠑⠁⢀⣶⣾⣿⣶⣭⡻⣿⣿⣷⣯⠁⠀⠀⣼
⣿⣿⣿⣿⣿⠿⢗⠏⠽⠋⠀⢀⠒⢫⣭⣝⣛⠿⢿⣿⣶⣭⣛⡉⠀⠀⢰⣿
⣿⣿⢱⣶⣦⠙⠁⠀⢠⣶⣄⢘⢿⢆⠻⣿⣿⣿⣷⣮⣝⡻⠿⠟⠀⢠⣿⣿
⣿⣿⣷⣝⢿⣷⣄⠀⢸⣿⣿⡀⢀⣴⡙⢮⣝⡻⢿⣿⠿⠟⠀⢀⣴⣿⣿⣿
⣿⣿⣿⣿⣿⠈⠛⣠⢀⠻⣿⠇⣼⢹⡇⣦⡙⢿⣷⣦⠀⢴⣾⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣧⠸⣣⡇⣶⢢⣆⢿⡾⣷⢿⣷⢳⣦⢲⠇⢸⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣆⠹⡼⠃⣾⣿⣎⠃⢿⡞⣿⡏⡿⠋⣠⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣶⣾⣿⣿⣿⣷⣌⣁⣉⣁⣴⣾⣿⣿⣿⣿⣿⣿⣿⣿",
    "⣿⣿⣿⣿⣿⣿⣿⢟⢿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⢟⡋⣾⡎⣛⠿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⡟⣵⠟⢻⣶⣾⡿⠛⣮⢻⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⢸⣿⢖⣪⣭⠙⠳⣶⡟⠀⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣎⢿⣌⠉⠁⠀⣠⣿⠁⣰⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⡷⣙⡛⠛⠛⠋⣡⣾⣿⡿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣇⢿⣿⣿⡔⠀⢸⣿⡿⣱⡹⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⡔⣮⣭⠁⠀⠈⠛⠓⠉⠣⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣮⡩⢵⣄⠀⣠⡤⣐⣵⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣷⣶⣶⣶⣾⣿⣿⣿⣿⣿⣿⣿",
    "⣿⣿⣿⣿⣿⣿⣿⡿⣫⣿⣶⣾⣭⡻⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⡟⡝⢿⣿⡿⠛⢻⣿⡜⣿⣿⣿⣿⣿
⣿⣿⣿⣿⡿⢿⡗⣕⢼⣿⣤⠴⣛⡍⢾⣿⣿⣿⣿⣿
⣿⣿⣟⣵⣾⣿⠎⢈⠐⣢⣶⣮⢻⣾⢇⣿⣿⣿⣿⣿
⣿⡿⣼⡿⣫⡵⣰⣿⢸⣿⣿⠟⢀⡁⢸⣿⣿⣿⣿⣿
⣿⡇⣫⣾⣿⡇⡿⠃⣿⢟⣅⢶⣿⢃⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣷⢠⡆⣵⡜⠿⡗⠁⣼⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣎⢜⣵⣾⡿⠂⢈⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣧⣛⠏⣾⣷⡄⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣮⣭⣵⣿⣿⣿⣿⣿⣿⣿",
    "⣿⣿⣿⢟⣩⣙⠻⢿⣿⣿⣿⣿⣿⣿⣿⣿⣿⡿⠟⠋⢉⣀⣤⣬⣝⡻⣿⣿
⣿⣿⢏⣾⣿⣿⣷⣄⠙⣿⣿⣿⣿⣿⣿⡿⠋⣠⣴⣾⣿⣿⣿⣿⣿⣷⡹⣿
⣿⣿⢸⣿⣿⣿⠿⣿⡆⠈⢏⣠⢹⣿⡟⢀⣾⣿⣿⣿⣿⣿⣿⣿⣿⣿⡇⣿
⣿⣿⡸⣿⡟⢁⣾⣮⠃⢀⡘⡱⢿⡿⣰⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⢣⣿
⣿⣿⣧⢻⣿⣿⡟⢵⣶⣿⣷⣿⡦⠀⢻⣿⣿⣿⣿⣿⣿⣿⣿⣿⡿⣣⣿⣿
⣿⣿⣿⣷⣝⠛⠰⡜⣿⣿⣿⡿⣱⡗⠀⠻⣿⠿⢋⣩⣤⡈⠙⣭⣾⣿⣿⣿
⣿⣿⣿⣿⣿⣷⡀⠀⢸⣿⣿⡇⠉⠀⠀⠀⠀⣰⣿⣿⣿⣿⡄⢹⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⡧⠀⠻⣿⣿⡿⠂⠊⠀⠀⠀⠻⣿⣿⣿⣿⣿⡄⢿⣿⣿⣿
⣿⣿⣿⢫⣶⣶⣄⠀⣠⣌⠁⠀⠀⠀⠀⠀⠀⠠⣌⠙⢿⣿⣿⣿⡌⢿⣿⣿
⣿⣿⡇⣿⣿⣿⡿⠃⣸⣿⣿⠖⠀⣠⣴⡆⢀⠀⠹⠃⠀⢨⡻⣿⣿⡌⣿⣿
⣿⣿⢸⣿⡿⠋⣠⣜⡻⠟⠁⠂⠀⡙⠛⠁⠘⠀⠀⠔⣴⣦⡙⣮⣝⢿⡜⣿
⣿⡇⣿⠋⣠⣾⣿⣿⡟⠀⢀⣤⣾⣿⣷⣶⣦⡀⠀⠟⢒⠒⠲⢿⣿⣷⣥⣿
⣿⠘⣡⣾⣿⣿⣿⣿⣷⣄⠠⢀⠈⠙⢿⣿⣿⣿⣿⣶⣤⣈⠀⠈⠻⣿⣿⣿
⣿⣾⣿⣿⣿⣿⣿⣿⣿⣿⣿⣶⣤⣤⣌⣛⣿⣿⣿⣿⣿⣿⣿⣶⣶⣝⣿⣿",
    "⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⡿⡛⣛⡛⢟⡻⢿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⡟⢡⡾⠋⣚⣛⣋⢵⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⢟⣤⡐⠕⡀⢹⣿⣷⣭⣛⠿⠿⠿⢿⣿⣿
⣿⣿⣿⣿⡇⣮⣵⣿⣵⢻⣿⣿⣿⢫⣬⣭⣭⠶⢮⢻
⣿⣿⣿⣿⣷⢹⣿⣿⣿⣧⡻⢿⡟⣵⡶⠶⠖⠛⢕⣵
⣿⣿⣿⣿⣿⣧⡣⡻⠮⣛⠿⠷⡠⣶⣾⣿⠆⣼⣿⣿
⣿⣿⣿⡿⣛⠫⢽⣮⣛⠿⠿⠿⠿⢊⣉⣁⢾⣿⣿⣿
⣿⣿⣿⣷⣶⣘⣭⣶⣶⡟⢕⡪⣖⣯⣿⣾⣥⣿⣿⣿",
    "⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⡿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⠿⠿⠿⢟⣛⣭⠕⠼⢿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⢟⠕⣀⠭⠭⢉⣡⣤⡶⢟⣵⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⡏⠀⠈⢀⣀⡀⠀⠀⢀⣐⣒⣒⣤⣴⡿⡿⣫⢝⣭⡆⣿⣿⣿
⣿⢇⣀⢐⣘⣛⠁⠀⠀⠈⠛⠿⢿⣿⡟⡜⡼⣱⣿⠏⠼⣛⢻⣿
⣕⣛⡁⣴⣿⡿⠃⠀⠀⠀⠀⠀⠀⠀⠁⠁⠡⠟⣡⣶⣿⢣⣿⣿
⣿⣿⠃⠀⠀⠀⠀⠀⠀⢠⣀⠀⠀⠀⠀⠀⢀⣴⣝⢉⣤⡶⣢⣿
⣿⣿⡀⢀⣀⡀⠀⠀⠀⠀⠻⠷⠒⠀⣤⡰⣮⣝⡻⢷⡡⣾⣿⣿
⣿⣿⣧⢻⣿⣿⣿⣶⣄⡀⠀⠳⢶⡸⣮⡑⠿⣿⣿⣷⣦⡻⣿⣿
⣿⣿⣿⣧⡻⣿⣿⣿⣿⣷⣄⠀⠀⠀⠉⠛⠳⠦⣭⣍⣛⣛⣘⢿
⣿⡿⣫⡍⠭⣤⣈⡉⠛⠻⠿⠇⠀⠀⢀⣠⣄⣀⠤⣮⣭⣭⣭⣾
⣿⣷⣵⣜⣭⣤⣤⣴⣶⣏⢖⣓⡰⣚⣪⣭⣵⣶⣝⣼⣿⣿⣿⣿",
    "⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣶⣌⢝⢿⣿⣿⣎⠝⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⢸⣷⢹⣿⣿⡜⡜⡷⡹⣿⡿⢿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⢣⣿⠟⣼⣿⢟⣵⠇⣡⡇⣫⡾⣱⠹⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⠟⠵⠛⢁⣘⣭⠶⠟⠁⡰⣫⣾⢏⣾⢣⡇⣿
⣿⣿⣿⣿⣿⣿⣿⠿⣛⣫⡵⠶⣒⣚⡭⠵⠒⣉⢄⣪⣾⡿⣱⣿⢏⣾⣿⢸
⣿⣿⣿⣿⣿⢟⣵⡿⣫⠵⠚⣉⣥⣴⡶⠞⠫⣶⣿⣿⢟⣼⣿⡟⣼⣿⡏⣾
⣿⣿⣿⣿⢣⢫⢪⠞⠁⠒⠋⠉⠁⢀⣴⣿⠟⠂⠙⠫⢾⣿⡿⣱⣿⣿⢱⣿
⣿⣿⣿⡏⢢⢣⠃⠀⠀⠀⠀⠀⣰⣿⡿⠁⠀⠀⠀⠀⠀⠹⢣⣿⣿⢣⣿⣿
⣿⣿⣿⢡⢢⠃⠀⢤⣀⠀⠀⠀⣿⣿⠁⠀⠀⠀⠀⠀⠀⠀⠻⡿⣣⣿⣿⣿
⣿⡿⣫⣶⡦⢀⣁⣤⣭⡄⠀⠀⢿⣿⡀⠀⠀⠀⠀⠀⠀⠀⢀⢼⣿⣿⣿⣿
⣿⣬⣭⡅⢀⢸⣿⣿⣿⣿⣦⣄⣈⡻⢷⣄⡀⠀⠀⠀⢀⣴⡿⢎⣿⣿⣿⣿
⣿⣿⣿⣤⣵⣶⡶⠖⠂⣀⠄⠉⢉⣩⣵⡶⠶⢒⡒⣋⠔⢤⡸⠭⢐⠮⢻⣿
⣿⣿⣿⣿⣿⣿⣀⣤⠞⠀⣠⣶⣿⣿⣟⣬⣭⡤⡩⠔⢊⣡⣴⣾⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣷⣿⣿⣿⣿⣿⣿⣿⣯⣬⣭⣾⣿⣿⣿⣿⣿⣿⣿⣿",
    "⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⢟⣭⠭⠭⣝⣛⠿⢿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣮⣓⠽⠿⢆⣮⣭⣓⠮⣝⢿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⡿⢿⣿⣿⢟⣫⣬⣥⣝⢿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⡏⣿⠗⣝⣑⢟⣭⢭⢻⣿⣧⢻⣿⣿⣿⣿⣿
⣿⣿⣕⢝⣴⣾⡿⣫⢻⢣⡟⣼⡿⣿⣎⢿⣿⣿⣿⣿
⣿⣿⣧⢓⣛⠿⣮⣬⣚⡣⠬⡻⢁⣌⠙⣧⢻⣿⣿⣿
⣿⣿⣧⣃⠋⠁⠈⢻⡶⣰⣿⡡⣿⣿⢣⠟⢇⣿⣿⣿
⣿⣿⣿⢣⣿⢆⣄⣪⣶⡘⣿⣇⢿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣷⣥⣥⣾⣿⣿⣿⣷⣬⣬⣾⣿⣿⣿⣿⣿⣿⣿",
    "⣿⣿⣿⣿⣿⣿⡿⠿⠿⣿⣿⡿⢿⣿⡿⣿⣿⣿⣿⡏⣝⢿⣿⣿
⡫⢝⡻⢟⡭⠵⢤⣀⠀⠀⠬⠀⠀⠁⠀⠈⢁⣀⣈⠙⢎⢷⡙⣿
⣿⡷⠌⡞⡴⣷⡦⠈⢷⣆⠁⠿⠃⠀⠀⢾⣿⣿⣿⠇⣺⡜⣧⢹
⣿⣮⣥⣘⠸⠟⠀⠀⠘⣿⣦⣀⣀⡤⠤⠤⠔⠒⠒⣒⣪⡇⠿⡜
⣿⣿⣿⡟⡃⡀⠀⠀⠀⢻⣿⣟⢿⡍⠙⠒⠀⠀⠀⠘⢿⢇⣛⠆
⣿⡿⢟⢸⣧⣷⠀⠀⢠⢼⣿⣭⣓⠦⣀⠀⠀⠀⠀⠀⢞⣬⣝⢰
⣑⣬⣵⢢⣀⣈⣁⣤⣿⣿⣿⣿⣿⡷⢦⣍⠒⠄⠀⠀⠀⢺⢁⣾
⣿⢫⡍⠓⠉⠛⠫⡫⡫⣻⡿⣛⠋⠸⠃⠛⠀⠀⠀⠀⠀⢈⣾⣿
⡏⣤⠃⠀⢠⡄⢀⢿⣿⣿⣷⣭⡁⠀⣐⢃⣠⠇⠀⠀⢀⣿⣿⣿
⣿⣮⣦⣢⣷⣾⣿⣮⠛⢿⣿⣿⣿⣮⠭⠞⠋⠀⠀⢠⣾⣿⣿⣿
⣿⣿⣿⢟⡛⠉⠉⠀⠀⠀⢈⣥⣄⣀⣀⣀⠀⠀⠀⠀⠛⢿⣿⣿
⣿⣿⣿⣮⣘⣅⢖⣠⣶⣾⣿⣿⣿⣿⣿⣏⢖⣠⡘⢃⠀⣸⣿⣿",
    "⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⡿⣿⣿⠿⠿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⡿⣫⠢⣫⠖⢩⡾⠟⢛⡻⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣧⠻⢫⡤⠤⠶⣶⡿⢡⣾⣿⣿⡿⡛⣿⣿
⣿⣿⣿⢟⢍⣪⣤⡰⠩⡸⠛⠁⠛⢱⣎⢏⡾⠣⢿⣿
⣿⣿⣿⡀⢟⣛⢋⣠⣿⠄⠀⠀⠀⢠⠍⢠⡴⠟⣣⣿
⣿⣿⣿⣿⣿⣇⢿⣿⠏⠢⡀⠀⣠⣮⡴⠋⡠⠀⢈⣿
⣿⣿⣿⣿⣿⣿⣮⡉⢠⣷⣤⠘⣿⣿⣖⣋⠤⠂⣹⣿
⣿⣿⣿⢟⢛⣛⣫⣄⠠⡍⠐⠂⠀⢉⣉⣀⣴⣾⣿⣿
⣿⣿⣿⣬⣶⣶⣶⣦⣒⣀⣤⣴⣦⣄⣐⣹⣿⣿⣿⣿",
    "⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⡿⢟⣛⣭⣭⣭⡩⣭⣛⠿⢟⢿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⢫⣾⣿⣿⣿⠟⠛⠭⠬⣝⣻⣶⣧⡻⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣟⣵⡿⠋⠁⠀⡀⠀⠀⡈⡉⢉⠘⠿⢟⣢⢍⣭⣝⣛⡻⢿⣿⣿⣿⣿⣿
⣿⢸⠋⠀⣠⡴⠋⠀⠀⣰⣞⣵⣗⣴⣷⡗⣵⣿⣿⣿⣿⣿⡷⢮⣝⢿⣿⣿
⣿⡜⣠⣾⠿⠶⣚⣓⢤⡉⡉⣛⡚⣻⡫⣾⣿⣿⣿⣿⣿⣟⡻⣷⣮⡻⣿⣿
⣿⣷⣕⣒⣛⣭⠭⣉⠭⣉⣤⣭⣾⣿⢇⣿⣿⣿⣿⠿⣿⣏⡻⣿⣖⢥⢻⣿
⣿⣿⣿⣿⣯⣦⣭⣤⡰⡮⣭⣯⣥⠅⡠⢌⡻⣮⢻⣿⡎⡻⣮⢪⡻⡎⡎⣿
⣿⣿⣿⣿⣿⣿⣿⣿⠿⡢⠲⢷⣾⣿⣿⣷⡶⠝⢤⢻⢇⣷⣝⢇⣷⡹⣰⢹
⣿⣿⣿⣿⣿⣿⣿⣑⠭⡪⣪⣶⣮⣌⢭⣶⠾⡁⣼⣮⢨⣿⣿⣿⣿⡏⡏⣾
⣿⣿⣿⣿⣿⣿⣿⣷⣭⣾⣿⣿⣿⢟⡵⣢⢔⣼⣿⢟⣼⣿⢹⣿⢹⢇⣾⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⢟⢕⢡⢇⣵⣿⣿⢫⣾⡿⣣⣿⢟⣬⣾⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣿⡿⣛⣢⠭⢖⡫⠵⣛⣵⠿⢟⣑⣛⣵⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣶⣶⣶⣶⣾⣿⣶⣶⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿",
    "⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⡿⠿⠿⣛⣋⡩⣭⣭⣝⡿⣿⣿⣿⣿
⣿⣿⣿⣿⡟⠵⠾⢟⢛⢿⡻⢛⣘⣛⢿⣿⣎⢿⡿⣿
⣿⣿⣿⣿⢱⣾⢿⣶⣬⡾⣡⣿⣿⣿⢣⣛⡋⡸⡱⣹
⣿⣿⣿⣧⣛⠛⠋⢁⢜⣵⠿⣛⡫⢵⣿⡿⣡⢣⡕⣿
⣿⣿⣿⣿⣿⣷⣭⡵⣫⣶⣿⠿⠟⣓⣭⣾⣿⠱⢎⣿
⣿⣿⣿⣿⡿⣫⡥⣂⣛⣛⣓⣉⢤⣬⣛⠿⣃⠿⢇⣿
⣿⣿⡿⣫⣅⠿⡸⣿⣿⣿⣿⣿⠇⡿⠃⡈⠛⢇⣿⣿
⣿⣿⣇⢿⢱⣿⡖⣭⣭⣭⣭⢠⣶⣮⢻⡜⢄⣿⣿⣿
⣿⣿⣿⣿⣬⣛⠧⠻⠿⠿⠟⠼⠟⣋⣨⣾⣿⣿⣿⣿",
    "⣿⣿⣿⣿⣿⣿⢟⣩⣴⣶⣶⣶⣬⣛⠻⠿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⢟⢡⢛⢽⣿⣿⣿⡿⡙⣷⠙⠓⠦⣭⣙⠿⣿⣿⣏⠭⢛⡻⣿⣿
⣿⣿⠟⣵⢻⡸⣎⠀⣿⣿⣿⠀⣱⠏⠀⠀⠀⠀⠉⠻⣮⠻⣿⣿⣦⢠⣜⢿
⣿⡏⣼⡏⢠⣉⠪⠛⠧⠿⠼⠋⠁⠀⠀⠀⠀⣠⡆⠀⠘⣧⢹⣿⣿⡇⣭⡜
⣿⢠⣿⡀⢸⣯⠻⢶⣄⠀⠀⠀⠁⠀⡠⠖⠛⢡⡿⠀⠀⠘⡆⣿⣿⡇⣈⡁
⣿⢸⣿⣧⡀⠻⣧⡐⣮⠃⠀⠀⠀⠸⡰⢟⠠⠛⠁⢀⣆⠀⡇⣿⣿⠱⠛⠀
⣿⣆⢻⣏⠻⢦⣀⠉⠀⢀⣶⢤⣤⡀⠀⠀⠀⣀⡤⠊⡼⡸⢰⠟⠵⣿⠟⢀
⣿⣿⣦⡙⢆⠀⠈⠙⠛⠉⠀⠀⠀⠉⠙⠛⠋⠁⠀⡰⡱⢡⢏⣾⣿⡶⠀⣾
⣿⣿⣿⣿⠦⠙⢦⣄⡀⠀⠀⠀⠀⠀⠀⠀⠀⣠⡾⢋⣴⣿⡜⢉⣥⣀⢰⣿
⣿⡟⢩⣶⣿⣶⠄⠈⠛⠷⣤⣤⣤⣤⣴⠾⠛⡉⠰⢿⣿⣿⣧⡈⠻⣿⠇⢹
⣿⠀⠀⣉⣉⠁⣴⣶⡆⠀⠈⠉⠛⠉⠁⠀⠸⠋⢰⣷⣮⠙⠿⡟⢠⣤⣀⠸
⡇⠀⣾⣿⡿⠛⣬⣛⡀⠀⢾⣦⣤⣾⠇⠀⠀⠀⠈⠻⠟⢁⣴⣶⣌⠻⠃⢀
⣿⣄⠙⠛⠁⠈⢿⣿⣿⣷⡄⠉⠉⠀⣠⣾⣷⣦⣄⢀⠀⠈⠻⠿⠋⠀⣠⣿
⣿⣿⣷⣦⣄⣀⠀⠈⠉⠉⢀⣀⣤⣾⣿⣿⣿⣿⣿⣿⣷⣤⣀⣀⣤⣾⣿⣿",
    "⣟⠛⠻⢿⣿⣿⣿⣿⣿⣿⣿⠿⠛⠛⢻⣿⣿⢟⡅⣿
⣿⣷⣄⢤⣝⢿⣿⣿⣿⡟⣵⣦⢄⣴⣿⢟⣵⣿⡇⣿
⣿⣿⣿⢗⢭⣷⣶⣶⡶⢼⣏⢵⣿⣿⣕⠿⣿⡫⣾⣿
⣿⣿⠣⣧⣡⡿⣿⣿⣌⣠⠿⣎⢿⣿⡿⠋⠚⠉⣨⣿
⣿⠇⢦⣾⣝⣫⣝⣛⣽⣷⠬⣾⡎⣿⣦⡀⠀⠺⣿⣿
⣿⣄⢠⣿⣿⣿⣿⣿⣿⡵⣠⣾⡷⢹⣿⣿⡆⠀⣿⣿
⣿⡇⣿⣿⣿⣿⣿⣿⡿⣿⣟⣡⣤⡄⣿⡟⠀⣸⣿⣿
⣏⠁⠹⣿⣿⣿⣿⣿⢸⣿⣿⣿⡛⠁⠛⣀⣴⣿⣿⣿
⣿⣷⣤⣬⣝⡛⠋⠁⣠⡻⣿⣿⡿⣡⣾⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣶⣎⠁⣹⣿⣿⣿⣿⣿⣿",
    "⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⠿⠛⠋⢉⣉⣙⣛⣿⣿⣿⣿⠿⢿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣿⡿⣛⣭⣤⣤⣤⣭⣛⠿⠟⠛⠋⠉⣁⣠⣤⢄⣙⢿
⣿⣿⣿⣿⣿⣿⣿⣿⠟⠌⢻⣿⣿⣿⡟⠍⢻⣿⣦⡀⠀⢾⣿⣿⣶⣮⡻⣾
⣿⣿⣿⣿⣿⣿⣿⣵⣿⡲⠿⠽⠿⢿⣿⣶⣿⣿⣿⣷⠰⡂⠈⢩⣟⣻⢷⢻
⣿⣿⣿⣿⣿⣿⢇⣿⣿⣿⣦⣭⣴⣿⣿⣿⣿⣿⣛⣭⣾⣿⡆⡾⣻⣽⢳⢹
⣿⣿⣿⣿⢟⡕⣼⣿⣿⣿⣿⣿⡟⠉⠙⢿⣿⣿⣿⣿⣿⢫⣾⣷⣽⣓⣯⣿
⡟⣿⣿⠇⠙⢣⣿⣿⣿⣿⣿⣿⠀⣀⣀⡀⠰⣶⣭⣻⡙⠊⢿⣿⣿⣿⣿⣿
⡇⡜⣿⣷⣾⢸⣿⣿⣿⣿⣿⣿⣸⣿⣿⣿⣦⢻⣿⢿⣷⠀⠈⠙⠻⣿⣿⣿
⡇⣿⣎⢿⣿⡜⣿⣿⣿⣿⣿⣿⣇⣿⣿⣿⣿⡎⣿⣧⠈⢣⣾⣷⣤⠈⠻⣿
⣿⢸⣿⣮⢻⣧⠈⠻⣿⣿⣿⣿⣿⣜⢿⣿⣿⠇⡿⢟⣴⣿⣿⣿⣿⣷⠀⢹
⣿⡇⣿⣿⣷⡙⣷⡤⡀⢉⠙⠛⠿⠟⠓⠉⠩⣶⣾⣿⣿⣿⣿⣿⣿⡟⠀⣸
⣿⣿⡸⣿⣿⣿⣮⣾⣿⣷⣝⢷⣶⣔⢿⣿⣷⡌⢿⣿⣿⣿⣿⣿⠟⢁⣴⣿
⣿⣿⣧⢻⡿⣫⣝⣛⠿⢿⣿⣷⣝⠿⠷⡉⠉⠀⠈⠉⠉⠉⣀⣠⣴⣿⣿⣿
⣿⣿⣿⣧⣾⣿⣿⣿⣿⣷⣶⣮⣭⣭⣤⣬⣆⣠⣾⣿⣿⣿⣿⣿⣿⣿⣿⣿",
    "⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⡿⠱⣒⣙⠛⠿⠿⠿⢿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⡟⠍⣰⣯⡷⣺⣭⣲⠟⢩⡇⣿⡿⠿⣿⣿⣿⣿
⣿⡟⢡⣮⣽⣵⣏⠂⣹⣿⣗⡈⠘⣿⣷⡹⣪⢻⣿⣿
⣿⣷⣌⡙⠛⠿⢿⣿⣿⠿⠋⢻⣧⡘⢿⣷⢩⣆⢻⣿
⣿⣿⣿⡿⣡⡄⠀⠀⢀⣤⣄⣿⡏⣧⠈⠟⠰⠮⡀⣿
⡏⣭⣛⠇⢭⡱⡆⡴⣲⡝⡉⡈⣠⡉⢃⢀⣛⠗⠄⣿
⣿⡄⠛⣥⢶⣥⠀⠁⠋⠀⣅⡻⠘⢿⡾⠀⠉⠀⣼⣿
⣿⣷⡀⠘⠇⠁⠀⠀⠀⢸⣿⣿⠀⠀⠀⠀⣠⣾⣿⣿
⣿⣿⣿⣦⣤⣶⣶⣶⣶⣄⣛⣁⣀⣤⣴⣾⣿⣿⣿⣿",
    "⣿⣿⣿⣿⣿⣿⣿⣿⡟⠅⣿⣿⣿⣿⣿⠿⠿⠿⢿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⢟⡝⠌⡠⠕⡘⠭⠒⠊⠉⠥⠾⠿⠿⠿⣿⣿⣿
⣿⣿⢟⣛⠿⣣⣿⡇⠌⢀⠀⣠⡆⠀⠀⠉⠉⠉⠭⠶⢿⣿⣿⣿
⣿⡟⣼⡿⢱⣿⣿⢣⢑⢡⣾⡿⠀⢀⣀⠀⠀⠀⠀⠀⠀⣠⣭⣿
⣿⣇⣿⣧⣿⣿⢣⣿⠀⣿⡿⣡⠞⠉⣽⢀⣤⣤⣤⡀⠀⠈⢻⣿
⣿⣿⡎⡿⠻⣿⣿⣭⣾⣿⣴⣿⣠⠾⠃⢫⣶⢹⣶⠹⠀⠀⠀⢻
⣿⢟⡇⣇⠁⣿⣿⡿⠋⠭⢩⣿⠁⠀⠀⣿⡿⣸⡿⠀⠀⠀⠀⢼
⣇⢫⡶⠜⣷⣿⣿⣧⣤⣶⠿⠃⠀⣸⣆⢻⡇⡿⠁⣀⠀⠀⠀⠀
⣿⣮⣾⣿⡸⣿⣿⢟⣍⢀⣀⣠⣴⣿⣿⡜⡘⠁⣼⣿⣷⠀⡀⣰
⣿⣿⣿⣿⣿⣶⣶⣿⡿⣓⢊⣍⠛⠛⢛⣛⣬⣚⠿⢟⣁⠈⢣⣿
⣿⣿⣿⣿⣿⣿⣿⣥⣭⣭⣥⣥⣤⣴⣾⣿⣿⣿⠏⣘⠿⢃⣀⢿
⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣜⢟⣵⣝⢟⣼",
    "⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⢟⠍⠿⢟⡍⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⠟⠵⠿⢟⣵⠟⠒⠒⠪⢻⣿⣿⣿⣿⣿⣿
⣿⡿⣫⣶⣿⣿⣿⣾⣷⣓⣑⣀⣤⣜⢭⢍⣿⣿⣿⣿
⣿⢱⣿⣿⡟⠅⠰⣽⣿⣿⡿⠛⢿⣿⡎⣚⢻⣿⣿⣿
⣿⣧⡚⣚⡛⠻⣯⠵⣾⡟⢻⣶⡿⠛⡇⣵⣿⣿⣿⣿
⣿⣿⡿⠪⣥⠤⢉⣩⣵⣿⠻⠧⠻⡶⢿⢸⣿⣿⣿⣿
⣿⣿⣬⣭⣴⣏⣒⣪⣭⣶⣿⣿⣿⣬⣵⣿⣿⣿⣿⣿",
    "⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⡿⣿⣿⡿⢿⣿⣿⣿⣿⣿⢫⢻⢫⠻⣛⢿⣿⣿⣿⣿⣿
⣿⣿⡟⣼⣬⣵⣞⡱⣿⣿⣿⢿⠃⣛⡣⢿⡎⣿⣷⡝⣿⣿⣿⣿
⣿⢱⣅⣿⣿⣿⣿⣿⡎⣿⢣⣷⠿⠛⠛⢷⣭⣛⢿⣿⣎⢿⣿⣿
⣿⣧⢻⣿⠿⣛⣭⣭⣥⢅⣿⠃⠀⠀⠀⠀⢻⢰⣿⣿⣿⡎⣿⣿
⣿⣿⢣⣵⣿⣿⣿⠿⠿⣿⡇⠀⠀⠀⠀⢀⡞⣼⣿⡿⠿⡇⣿⣿
⢫⣵⣶⣿⡟⠉⠂⢟⣻⣿⣷⣄⣀⡤⢔⣫⣾⣿⣿⠋⠙⣆⢿⣿
⡸⣿⣭⡿⠿⠿⣟⠛⣿⣿⣿⣿⠿⠿⣿⣿⣿⡸⣿⣷⣾⣿⡜⣿
⣿⣶⣄⠤⠤⣤⣬⣾⣿⣿⣿⢱⣿⣿⣮⢻⣿⢗⣙⢧⣼⣿⡇⣿
⣿⣿⣿⣿⡟⣤⣄⠀⣩⡭⣡⣿⣿⣿⡏⣬⣶⣿⣿⣷⢩⢩⢆⣿
⣿⣿⣿⣿⣐⣔⣭⣾⡯⠪⠫⢛⣛⣭⣾⣿⣿⣿⣿⣿⣷⣷⣿⣿",
    "⣿⣿⣿⣿⡿⣱⣮⣭⣝⡻⣿⠿⣛⣭⣖⢼⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⡇⣿⡿⣱⣎⢝⡴⠋⠁⠀⠈⢳⡝⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⢟⣫⣴⣾⣿⡋⣾⠁⠀⠀⠀⠀⢀⠇⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⢫⣭⣑⡻⣿⣿⣿⣿⢿⣧⣄⡀⠀⠀⠀⠀⠀⢛⠿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣷⢝⠿⢣⣿⡿⠋⠱⣶⣽⣿⣿⣷⣶⡄⠀⢀⡾⢟⣼⣿⣿⣿⣿⣿⣿⣿⣿
⡏⣾⣶⠿⣿⣧⣥⡤⠷⢟⣭⡻⡻⠋⠀⠀⠨⠾⠿⢿⣿⣿⣿⣿⣿⣿⣿⣿
⣷⣝⣛⢚⣭⣵⣶⣾⣿⣿⠿⠋⡪⢂⣀⣀⠀⠀⠙⢇⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⠗⢀⣬⠍⡉⠁⠀⢠⡖⣼⣿⡿⠿⠃⠀⠀⠞⢫⢆⣿⣿⣿⣿⣿⣿
⣿⡿⠱⢆⣾⣿⢸⣿⡿⣱⣿⣷⡝⣵⠶⠆⠀⠀⠀⠀⢀⡾⣛⢿⣿⣿⣿⣿
⡿⣱⣿⡎⢿⡿⣸⣿⡸⣿⣿⠿⣣⣶⣿⣷⣆⠀⣶⣷⡈⠈⠛⢸⣿⣿⣿⣿
⡇⢎⡿⢗⢠⡈⢿⣿⣿⠮⠁⣻⣿⣿⠟⠉⠀⢸⣿⣿⠃⠀⢦⣌⢭⣭⣶⠎
⣿⣶⣾⣿⢪⣤⡄⠀⠀⢀⣀⣈⡉⠁⢀⣄⡀⠀⠉⠁⠀⠀⠀⠉⠀⠉⠁⢠
⣿⣿⣿⢟⢣⢝⡃⠀⠀⠀⠙⠛⠁⠀⠈⠿⣛⣭⣭⡀⠀⠀⠀⠀⠀⣀⣴⣿
⣿⣿⣷⣭⣥⣔⣛⣢⣤⣤⣶⣶⣿⣶⣶⣜⠵⠆⣉⡡⠶⢄⣴⣶⣿⣿⣿⣿",
    "⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣟⣵⣯⣟⡟⢟⣝⣫⡝⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⡫⣾⣿⣿⢟⡼⢛⣭⣶⠇⡿⡛⣿⣿⣿⣿
⣿⣿⣿⡫⣿⣿⣿⣣⡿⢑⢕⣿⡿⣨⡾⡱⢟⢻⣿⣿
⣿⣿⣿⡯⣞⣿⣥⡿⣡⡵⡹⡫⣪⡎⣿⣮⣧⣛⡻⣿
⣿⣿⣯⡲⠮⣿⡜⠵⢛⣎⢾⡿⠛⣿⣏⣹⡷⢭⡺⣿
⣿⣿⡇⣧⣴⢏⢾⡿⣸⡿⣸⣷⣤⣟⡻⠿⠷⢞⣘⣼
⣿⣿⣷⢻⠿⠬⢾⢞⢍⣾⣿⡿⢟⣫⣾⣿⣿⣿⣿⣿
⣿⡿⣃⡣⣛⣴⣶⢏⣚⠿⣫⣾⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣶⣾⣿⣿⣿⣷⣶⣾⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿",
    "⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⡿⢟⣛⣭⢻⣿⣿⣿⣿⣿⠿⣛⣫⢝⣿⣿
⣿⣿⣿⣿⡱⡹⢟⣵⣾⣿⣿⢣⢿⢿⢫⢛⣭⡶⠿⢿⣏⡚⣻⣿
⣿⣿⣿⢫⡳⣱⣿⣿⣿⡿⠃⣱⢱⣡⣿⠞⠁⠀⠀⠀⢫⣾⣿⣿
⣿⣿⣿⣷⡍⢿⣿⠿⠛⣁⣣⡏⣾⡿⠁⠀⠀⠀⠀⢀⡿⠿⣿⣿
⣿⣿⣿⠿⠟⠀⠠⣴⣿⣿⣿⣼⣿⠁⠀⠀⠀⠀⣠⣴⡞⣵⠿⢿
⣿⣿⣿⣮⡝⡻⠿⣸⣿⣿⢟⣜⢿⣦⣀⢀⣠⣬⡻⣿⣬⡶⢫⣾
⣿⣿⣿⣿⢃⣿⣿⣿⡿⠃⠂⣫⣾⣿⣿⡷⣹⣿⣿⣮⠁⢠⣿⣿
⣿⣿⣿⣧⢻⣿⣋⣿⠷⠟⠋⠑⠎⢿⡿⢞⡻⣿⣿⣽⣷⠕⣮⡝
⣿⣿⣿⣿⢗⣉⠉⠀⠀⠀⠀⠀⡰⣫⣾⡿⠷⢹⣠⡟⣵⣿⡜⣵
⣿⣿⣿⢏⣾⣿⢟⣴⠇⢦⣄⠉⠒⢉⢴⣶⣾⡌⢫⠚⣿⣿⡀⢹
⣿⣿⣕⣒⣐⣵⣿⣯⣚⣓⣊⣤⣶⣿⣷⡉⠍⠯⢌⡫⠭⠭⢝⣼",
    "⣿⣿⣿⣿⣿⣯⡒⠮⣝⢿⡟⡝⣿⣿⣿⡿⢏⣮⡭⠍⣻⣿⣿⣿⣿⣿⣿⣿
⣕⢮⣛⠿⣿⡿⣸⡟⠈⢱⢡⣷⢹⠿⣫⠾⠋⠀⢀⣤⡝⣿⣿⣿⣿⣿⣿⣿
⣿⣷⣝⢷⣮⠃⢿⠀⡰⣤⠘⢳⡖⠉⠀⠀⠀⠀⠀⢻⣿⢘⠕⣹⣿⣿⣿⣿
⣿⣿⡿⠗⠙⢿⠆⠈⢱⣿⣶⣿⣷⣶⣦⣄⠀⠀⠀⠸⡣⠋⢰⣿⣿⠿⡛⣿
⡿⢫⣶⣦⠀⢠⢀⣠⣾⠿⠋⣴⡎⣿⣿⣿⡷⠀⠐⠊⠀⠀⠛⣫⣵⠋⣰⣿
⢸⠇⠛⣋⢀⣿⣿⣷⣥⣄⡡⠵⠊⢦⡀⠈⠀⠀⢀⣤⣄⠀⠀⠀⠁⣐⣛⠻
⡇⣄⠀⢙⣘⠿⠥⠒⢉⠁⠀⠀⠐⠌⣾⠆⠀⠀⣾⣿⠋⡴⠶⠦⠀⠋⢡⣾
⣿⢖⢿⣿⣿⣿⣿⡌⢀⠄⠰⢂⡡⠞⠋⠀⣀⡀⣨⣵⣶⣾⣿⣿⡎⣷⣬⢻
⡏⣚⡸⣿⣿⣿⣿⣿⡆⣭⣭⣭⣦⡄⣤⣮⠉⢑⣛⢿⣿⣿⣿⡿⠃⠹⢏⣾
⠘⣵⣶⣝⠻⠿⣫⣝⠷⢹⣿⣿⣿⡇⢿⡿⢃⡉⠭⢀⣭⣉⠁⠀⠀⠀⠈⢿
⣄⠻⢏⣶⡄⢰⣿⣿⣆⠁⠙⣛⣉⣀⣈⡁⠀⠉⠁⢀⢠⣶⣿⣿⣷⠀⠀⠈
⣿⣦⡀⠉⠁⢠⡛⠛⠁⠀⠀⠈⠉⢤⣤⣤⣀⠀⠀⣾⣎⢿⠿⠛⠁⠀⠀⠀
⣿⣿⣿⣶⠤⣈⠿⠿⠁⣴⣦⠀⠀⠀⠉⠛⠋⠀⠀⢈⣿⠇⠀⠀⠀⠰⠇⠘
⣿⣿⣿⣕⣛⣛⣛⣠⣤⣬⣵⣶⣦⣤⣤⣤⣤⣀⣀⣈⣁⣀⡲⠾⠿⢖⣠⣾",
    "⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⢟⣭⣶⣶⣮⣝⣫⣭⣶⠂⠀⠈⣿⣿⣿
⣿⡟⠉⣠⡆⣿⣿⣯⡝⣿⣿⣿⡟⠃⠀⠀⣰⣿⣿⣿
⣿⣿⣄⠙⢣⣮⣛⣋⣵⣿⣿⣿⣧⡀⠀⡾⢟⡻⣿⣿
⣿⣿⣿⡇⣿⣿⣹⣿⣼⣿⣿⢫⣭⡻⣧⢺⡟⣼⣿⣿
⣿⡏⣶⣾⣿⣿⣿⣄⣸⣿⣿⣿⣿⢇⣿⡎⠿⢆⡹⣿
⣿⡿⠮⠝⣿⣿⣿⣿⣿⣿⠟⣭⡝⡻⣿⡇⣟⢿⣷⢹
⣿⡜⣛⣵⣮⣝⣿⣿⣿⡟⣼⣶⠾⣷⠹⢱⡟⣼⡿⣸
⣿⣿⣮⡀⢹⡿⢋⣛⡻⠷⠹⣇⠀⣸⢣⣭⣾⡿⣱⣿
⣿⣿⣿⣿⣷⣶⣿⣿⣿⣶⣤⣎⣉⣑⣛⣫⣵⣾⣿⣿",
    "⠉⠉⠛⠿⢿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣧⠀⣾⣿⣶⣬⣙⠻⣛⣛⠻⢿⣿⣿⣿⣿⠿⠿⠟⣛⡛⠛⠛⠿
⣿⣷⣜⢿⡟⣿⢱⣿⢟⣛⢻⣶⣬⣥⣶⣶⣾⣿⣿⣿⣿⠇⠀⣠
⡏⢶⣪⠳⢡⣿⣮⣛⠿⢟⣼⣿⣿⣿⣿⣿⢟⡻⠿⢛⣩⣴⣿⣿
⣜⠌⣿⡇⣿⣿⡹⣸⣿⣿⣇⢏⣿⣿⣿⡏⣮⣿⠸⢟⣛⡭⠵⣊
⢟⣓⠜⢸⣿⣿⣿⡻⢿⡿⣻⣿⣿⣿⣿⣸⣿⡿⣘⡫⣡⣴⣿⣿
⣷⣮⡝⢸⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣇⢛⡣⣭⡭⢝⣿
⣿⣕⣚⢸⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⢸⢿⣆⢾⣿⣿
⣿⣿⣿⡎⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⠿⠿⠜⡆⣿⡎⣿⣿
⣿⣿⣿⣿⡜⣿⣿⣿⣿⣿⣿⣿⣿⣿⡿⣡⣛⣘⣃⢱⡿⢡⣿⣿
⣿⣿⣿⣿⣿⡜⣿⣿⣿⡿⣛⣛⣛⠿⠇⣿⡑⠀⣹⠘⣡⣿⣿⣿
⣿⣿⣿⣿⣿⣕⣐⣊⣫⣾⣿⣿⣿⣿⣦⣬⣛⣛⣵⣿⣿⣿⣿⣿",
    "⣿⣿⣿⢟⣭⣭⡻⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⡏⣾⣿⡙⣡⣶⣶⡝⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⡇⣦⠙⠋⠘⢿⣯⣛⠀⠿⢿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣷⢉⣤⠀⠀⣀⣴⡶⠊⣹⢇⣿⣿⣿⡿⠿⠿⣿⣿⣿⣿⣿⣿
⣿⡿⡸⠙⢶⡟⢿⣿⣟⢚⣵⡿⣫⡖⣵⣾⢟⣫⣬⣛⡻⣿⣿⣿
⣿⣇⢟⣷⣶⢷⠾⠛⠁⣘⢿⡇⢿⠈⠻⠃⠙⠛⣛⣭⣭⣜⢿⣿
⣿⣿⣷⡍⣵⣶⣶⣶⣿⣿⣷⡕⠀⠀⠀⠀⠀⠀⠙⠿⣿⣿⣧⢻
⣿⣿⣿⢣⣌⠛⢇⣿⡏⢻⣿⣥⣤⣀⠀⠀⠀⠀⠘⢿⣶⣭⡛⣼
⣿⣿⣿⣮⡉⢀⣼⣿⢃⠐⠿⣿⢻⣿⣷⡀⠀⠀⢠⣤⣝⢿⣿⢸
⣿⣿⣿⣿⠏⣾⡿⢃⣾⠀⠀⢀⠸⣿⣿⡇⣦⡀⠘⠿⢿⣧⡣⣿
⣿⣿⣿⣿⣄⣀⣰⡿⠃⠀⢀⣾⣷⠹⣿⠃⣿⣿⡆⣾⣧⣿⢇⣿
⣿⣿⣿⣿⣿⣿⣿⣀⣀⣠⣾⣿⣿⡀⠀⢀⣿⣿⣿⣮⣭⣶⣿⣿",
    "⣿⡿⣿⣿⢟⣭⣵⣶⣮⣛⢿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⡇⠈⠇⣿⣿⠟⡁⢘⠿⣷⠝⢿⣟⢿⣿⣿⢟⣭⣝⡻⣿⣿⣿⣿⣿⣿⣿
⣿⡧⣫⣾⣿⢷⣿⣏⠈⠙⠀⠀⣀⣭⢞⣛⢱⣿⣿⣿⣿⣎⢿⣿⣿⣿⣿⣿
⣿⢣⣿⣿⣃⣠⣿⣿⣦⡻⣿⣿⠿⠱⠟⠃⢿⣿⣿⢟⣭⣵⣶⣭⡻⣿⣿⣿
⡏⢾⡿⢿⡟⣽⣿⣿⣿⣿⣮⡱⡿⠀⠀⠀⠈⠉⠀⢿⣿⣿⣿⣿⣿⣎⢿⣿
⣷⣶⣾⣪⢢⣿⣿⣎⢿⣿⣿⣿⣦⡀⠀⠀⠀⠀⠀⠀⠙⠋⠉⣩⣝⠿⣸⣿
⡿⢁⣿⢇⢻⣿⣷⢝⢸⣿⣿⣿⣿⣿⣣⣦⡀⠀⠀⠀⠀⠀⠸⣿⣿⣷⡝⣿
⣿⣾⢱⣿⣷⠙⠻⠇⣿⣿⡏⣿⢿⣿⣿⣿⣿⡆⠀⠀⠀⠀⠀⠙⠻⣿⣿⢸
⣿⣿⣮⣬⣶⣿⣷⣆⢿⣿⡇⠁⣿⣿⣿⣿⡿⠃⠀⠀⠀⠀⠀⢀⣴⣬⡛⣼
⣿⣿⣿⣿⣿⣿⣿⣿⢸⣿⡇⠀⠙⠟⠋⠁⠀⠀⠀⠀⠀⣀⡀⣿⣿⣿⣿⡸
⣿⣿⣿⣿⡿⢟⣛⣫⣬⣭⣅⠀⠀⠀⣀⣤⣤⣄⣀⠀⣼⣿⣷⡹⣿⣿⣿⡇
⣿⣿⢟⣵⣾⣿⣿⡿⠿⣛⣫⣴⣾⣿⣿⣿⣿⡿⢟⣵⣿⣿⣿⡇⣿⣿⡿⣱
⣿⢣⠿⣛⡻⣉⣴⣾⣿⣿⣿⣿⣿⡿⠿⣛⣵⣾⣿⣿⣿⣿⡿⡱⠿⣫⣾⣿
⣿⣴⣿⣯⣚⣛⣫⣭⣭⣭⣭⣵⣶⣮⣭⣭⣝⣛⣛⣛⣭⣭⣾⣿⣿⣿⣿⣿",
    "⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⡿⢿⣿⣿⣿⣿
⣿⣿⣿⣿⢏⡶⠝⠫⣭⣭⣭⣭⣝⣫⠞⠳⡹⣿⣿⣿
⣿⣿⣿⣿⢨⢪⣾⣿⠟⢃⠿⢿⣿⣧⡀⢀⢇⣿⣿⣿
⣿⣿⣿⠣⡫⢜⢿⡇⡔⡕⠉⠕⡝⣿⣿⣿⣆⢿⣿⣿
⢟⣛⡋⣜⠄⠡⣣⣾⣷⣕⠤⢔⣵⣿⣟⣭⣵⢖⣼⣿
⣶⣤⡁⣿⣿⣿⣯⡉⢉⣿⣿⣿⣿⣿⣟⡋⠁⢸⣿⣿
⣿⣿⣷⡘⣿⣿⣿⣷⣾⣿⣿⣿⣿⣿⡿⠁⢀⣾⣿⣿
⣿⣿⣿⣿⣦⣙⠛⠿⠿⠿⠟⠛⠛⢉⣠⣴⣿⣿⣿⣿
⣿⣿⣿⣿⣿⡏⠶⢆⣠⣶⣦⣐⠶⠶⣹⣿⣿⣿⣿⣿",
    "⣏⢭⣝⡻⢿⣿⣿⣿⢫⣵⣶⢮⣝⢿⣿⣿⣿⣿⡿⢟⣫⠭⢖⡆
⣿⣎⢯⣙⠳⢮⠝⠃⣿⣿⣧⡛⢋⡜⠛⠻⠟⡵⠞⠉⠀⣠⢞⣼
⣿⣿⣷⣮⢕⣶⣶⣦⡙⠿⠿⠿⠛⠁⣸⣷⣼⣄⡠⢒⣭⣶⣿⣿
⣿⣿⣿⢏⡾⣫⠭⢭⡻⣶⣤⣤⢔⣚⣛⡻⢿⣶⣦⠙⣿⣿⣿⣿
⡟⣭⠋⣼⢱⠁⠀⠓⢱⢹⣿⢱⠋⠀⠀⠮⢣⢻⣿⡆⢹⢟⣛⢿
⣇⢿⢠⣿⣎⠦⣀⣠⢎⣾⣿⡸⣄⠀⠀⢀⡜⣼⣿⣵⣷⣿⠏⣼
⣿⡸⣼⣿⣿⣷⣶⣶⡙⠛⠛⢋⣶⣭⣭⣵⣾⣿⣿⣿⣿⠏⣼⣿
⣿⣇⢻⣿⣿⣿⣿⣿⣿⣶⣶⣿⣿⣿⣿⣿⣿⣿⣿⣿⡿⢰⣿⣿
⣿⣿⠸⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⠃⢸⣿⣿
⣿⣿⣇⠹⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⡿⠃⢀⣾⣿⣿
⣿⣿⠿⠂⠈⠙⠿⣿⣿⣿⣿⣿⣿⣿⣿⣿⠿⠋⠀⠀⠚⠿⢿⣿
⣏⠀⠀⠀⠀⣀⣀⣠⣬⣭⣭⣭⣭⣭⣭⣤⣤⣀⣀⡀⠀⠀⠀⢈",
    "⣿⣿⣿⣿⠿⣿⣿⣿⣿⣿⣿⡿⢿⢟⡻⢿⣿⣿⣿⣿
⣿⣿⢟⠕⠈⠲⣭⣙⣛⣋⡵⠊⠘⡼⡈⠑⢝⢿⣿⣿
⣿⢏⢎⠀⠀⣾⠟⡟⢻⠻⣷⡀⡿⠁⠘⡄⠀⢣⢻⣿
⡟⡜⣼⢰⣧⡸⣠⠀⠀⣄⡸⣰⡀⢺⣿⡸⡸⡄⠁⢿
⢣⢣⣿⡇⣿⣿⣮⡩⣭⣽⣾⣿⡇⢸⣿⡇⡇⣷⡄⢸
⡜⡜⣿⣿⡸⣿⣿⣿⡦⣍⢉⡉⡀⣾⣿⣷⡇⣿⣧⢸
⣷⡱⡹⣿⣷⡹⣿⡟⡽⣣⣿⡇⡇⣿⣿⣿⣼⣿⡏⣸
⣿⣿⣎⢎⣿⣿⢏⢞⣼⣿⣿⢱⢱⣿⣿⣿⣿⡿⢡⣿
⣿⣿⣿⣷⡿⢑⣵⣿⣿⣿⣿⠘⣼⣿⣿⣿⣿⢣⣿⣿
⣿⣿⣿⣯⣶⣿⣿⣿⣿⣿⣿⣰⣿⣿⣿⣿⣿⣿⣿⣿",
    "⣭⣭⣛⡻⢿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⡿⣛⣯⣭⣷⣶⣶⣶⡶⣢⣶
⣿⢹⣿⣿⣷⣮⡿⢿⣿⣿⣿⢟⢿⣿⣿⣟⣵⣿⣿⣿⣿⣿⣿⣿⣟⣾⣿⣿
⣿⣇⢿⣿⣿⣿⠃⣷⣝⣛⠵⠿⠟⣿⢟⣾⣿⣿⣿⣿⣿⣿⣿⡿⣼⣿⣿⣿
⣿⣿⢸⣿⣿⣯⡒⣀⣒⣵⣭⠤⣭⡸⡻⠿⣛⣛⠿⠿⣿⣿⣿⡇⣿⣿⣿⣿
⣿⡟⣼⣿⣿⣿⡇⣇⢨⣝⠋⣴⡎⢷⡹⣿⡎⡶⣩⣟⢶⣭⣛⢿⡹⣿⣿⣿
⣿⢣⡿⢟⣻⣽⣷⢹⠀⡏⠀⢹⠀⠈⢷⡙⣵⢣⣿⣿⣷⣻⣿⣷⣕⢝⣿⣿
⡻⢮⣾⣿⣿⣿⣿⡜⡆⠀⠀⠀⠀⠀⠈⢷⡱⣿⣿⣿⣿⠧⣛⣭⣭⡫⣊⣿
⣿⣷⣮⢿⣿⣿⣸⣧⢻⡀⠀⠀⠀⠀⠀⠘⠷⣙⣫⣭⣶⣿⣿⣿⣿⣿⢸⣿
⣿⣿⣿⣏⣿⣇⣿⣿⣇⢧⠀⠀⠀⠀⢀⣴⣿⡿⣟⣿⣿⣿⣿⣿⠿⡳⣿⣿
⣿⣿⣿⣿⣸⠸⠿⣿⣿⣎⢧⡀⢰⡀⣾⢟⣽⣿⣿⣿⡿⢟⣿⣵⣿⣿⣾⢿
⣿⣿⣿⣿⣿⣿⣿⣷⣯⡻⣎⢷⡸⣇⠰⣿⡿⣛⡍⠶⣿⣿⣿⡝⣿⣿⣯⣾
⣿⣿⣿⣿⣿⣿⣿⣟⣯⣷⠮⡪⢻⣌⠀⠻⡿⣸⡇⣻⢷⣯⡻⣿⣾⣿⣿⣿
⣿⣿⣿⣿⣿⣿⢿⣫⣾⣧⢿⣿⣷⣝⢿⣶⣾⣿⣻⢿⣣⣟⣞⣻⢿⣿⣿⣿
⣿⣿⣿⣿⣯⣚⣭⣷⣶⣯⣵⣿⣿⣿⣷⣮⣭⣷⣿⣾⣵⣶⣿⣭⣷⣿⣿⣿",
    "⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⡿⡻⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⠟⢭⣭⠛⢏⣾⢿⣎⢟⣫⡉⠙⢿⣿⣿⣿⣿
⣿⣿⣿⢞⣓⠙⠀⣾⡏⣾⡟⠘⠋⣑⠛⢾⣿⣿⣿⣿
⣿⣿⣵⣭⡙⠢⠀⢿⣇⠿⠃⢀⡾⠋⣠⣴⣽⣿⣿⣿
⣿⣿⣿⣿⣿⣶⡄⡈⠉⠀⡀⠈⠰⣾⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⠀⠀⠰⠖⠀⠀⠀⢸⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣷⣄⡀⠀⠀⠀⠠⢾⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⡿⠋⠀⢹⣆⠀⠀⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣧⣀⣠⣾⣿⣦⣴⣿⣿⣿⣿⣿⣿",
    "⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣟⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⡿⢟⣛⣛⠿⣿⣿⢿⣟⣛⣛⡿⣿⣿⣿⣿
⣿⣿⠱⣿⣿⡟⣭⣄⠺⣛⣛⠛⠿⣢⣥⡻⣟⣯⣷⣾⣿⣿⣿⣿
⣿⣿⡸⣜⠿⢸⣿⢟⣴⣶⣶⣦⣦⡻⣿⣿⠸⠿⣿⣿⣿⣿⣿⣿
⣿⣿⣷⡹⣿⣶⣅⢿⣿⣿⣿⣿⣿⡿⢈⣵⣿⣿⣶⣝⢿⣿⣿⣿
⣿⣿⣿⡟⢮⣝⣛⠓⢨⠉⠉⡍⠀⠈⠻⣭⣷⣾⣽⡻⡟⣿⣿⣿
⣿⣿⣿⣦⡀⠛⠃⠒⢁⣀⣀⡈⠒⠊⠀⠉⠉⠀⣩⢟⣴⣿⣿⣿
⣿⣿⣿⣿⣿⣿⡀⠰⣁⣻⣿⣿⠆⠀⠈⢒⣾⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣷⣄⠀⠀⠁⠇⠀⢀⣠⣾⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣿⣦⠐⢶⣾⣄⠙⠿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣿⡿⠀⠀⣻⣿⣦⡀⢈⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣶⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿",
    "⣿⣿⣿⣿⣿⡿⠿⠿⢿⣿⡿⣛⣻⣭⣭⣝⡻⢿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⡿⣫⣵⣶⣾⣿⣿⣷⣮⡚⣿⣿⣿⣿⣿⣿⣷⠙⢻⣿⣿⣿⣿⣿⣿⣿⣿
⣿⡀⠈⠛⠿⢿⣿⣿⣿⡿⠃⠈⠛⠿⠿⣿⢟⣥⣴⣶⣶⣮⣝⢿⣿⣿⣿⣿
⣿⡿⣰⣿⣿⣷⣶⣭⡁⢶⣏⣉⣉⣉⣹⡦⢻⣿⣿⣿⣿⣿⣿⣷⢹⣿⣿⣿
⣿⡁⠻⢿⣿⣿⣿⣿⢗⣤⣭⣭⣭⣭⣭⣤⡈⢿⣿⣿⣿⣿⠿⠟⣠⣿⣿⣿
⣿⣷⣦⣄⠘⠛⠋⠁⣿⣿⣿⣿⣿⣿⣿⣿⣿⣦⠀⠀⠀⣀⣤⣾⣿⣿⣿⣿
⣿⣿⣿⣿⣿⠂⢺⣄⡈⠛⠛⠻⠿⠿⠿⠟⠛⣡⣴⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣆⠈⢿⣿⠆⠰⠆⠀⠀⣤⠀⢿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣷⣦⡍⠀⠀⠢⠤⠂⠀⠀⢠⣍⠻⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣷⣄⡀⠀⠀⠀⠀⢀⣈⣉⣴⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⡿⠟⢃⣴⣿⣷⣆⢻⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣯⣀⣴⣿⣿⣿⣿⣿⣦⡈⠙⣻⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣾⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿",
    "⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⡟⡵⠊⠻⠋⢩⠖⡮⢻⢛⣭⣭⣝⢿⣿
⣿⣿⢟⣛⡻⢷⢅⠴⠮⢾⣷⠄⠀⠙⠌⠻⠿⠟⠀⣿
⣿⢣⣿⡟⠁⡀⠐⠿⠿⠃⢀⣴⣿⣦⠀⠀⣦⣘⣣⣿
⣿⢊⡁⣠⣶⣝⣠⠤⠀⠀⢾⣿⣿⠟⠀⠀⢼⣿⣿⣿
⣿⣧⢣⣿⣿⢏⡶⣣⡖⣠⠆⠉⠀⡄⠀⣶⠈⣿⣿⣿
⣿⣿⣿⣿⣿⡘⣰⣯⣌⠱⣶⣿⠑⣠⣿⠘⢠⣿⣿⣿
⣿⣿⣿⣿⣿⣷⣿⣿⣿⣷⣿⣷⣾⣿⣿⣴⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿",
    "⣿⣿⣿⣿⣿⣿⣿⣿⣿⠟⢋⠁⠀⠀⢀⣦⣍⡛⢿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⠟⡡⣾⠿⢷⣶⣶⣿⣿⣿⣿⡄⠙⢿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⠟⡡⡪⠊⠀⠀⢀⣿⡿⣫⡽⠿⣿⣿⣶⡿⣝⢿⣿⣿⣿⣿⣿
⣿⡿⢛⣉⣠⣾⣯⣞⣄⡤⣰⢏⣿⣇⠀⠀⠀⢸⢻⣝⢯⣪⣷⣭⣛⠿⣿⣿
⠋⢾⣿⣿⠟⠉⠉⢻⣿⣾⣿⣾⣿⣿⣦⣤⣴⣎⣧⣿⠋⠀⠀⠙⣿⡿⠊⢻
⠀⠈⠀⣀⡄⠀⢀⣾⣿⠟⠉⠀⠈⣿⣿⣿⡟⠋⠙⢿⣦⣀⠀⢀⣿⣇⠀⡀
⡆⠀⢰⣿⡟⢰⣿⣿⣿⡀⠀⣠⣴⣿⡿⠿⠀⠀⠀⢸⣿⣿⣿⠟⡻⣿⣿⢇
⡇⠀⣾⣿⠃⠾⢿⣿⣿⠟⠛⠛⠉⣫⣶⣿⡀⢠⣴⣿⣿⣿⡟⠋⢀⠿⣫⣾
⡇⢰⣿⡟⠀⠀⠳⠖⠩⣤⡤⠀⣰⣿⣿⣿⡇⢸⠏⠀⠈⠿⠗⣀⣴⣾⣿⣿
⡇⠘⣿⠃⣿⣶⣄⣀⣀⡒⠒⢠⣿⣿⣿⡿⠀⠀⠀⠀⠀⣀⠀⢨⠝⠿⣿⣿
⣿⡀⢻⢸⣿⣿⣿⣿⣿⣿⠇⣾⣿⣿⡿⠃⣰⣤⣶⣶⠀⢨⢻⣷⡀⢹⢸⣿
⣿⣧⠸⢸⣿⣿⣿⣿⣿⠟⣼⣿⡿⠋⣠⣾⣿⣿⣿⠇⣠⢞⣼⣿⠇⡸⣸⣿
⣿⣿⣧⡸⣿⣿⡿⣟⡡⠾⢛⣡⣴⡾⢿⣿⡿⠟⢁⢄⣵⣿⣿⣿⢀⢇⣿⣿
⣿⣿⣿⣿⣯⣥⣭⣴⣶⣿⣿⣿⣿⣿⣶⣤⣤⣤⣵⣿⣿⣟⡛⠃⢜⣼⣿⣿",
    "⣿⣿⣿⣫⣷⢮⣝⢿⣟⣿⣿⢿⣿⣿⣿⠿⣿⣿⣿⣿
⣿⣿⣿⣷⡺⠿⠎⢞⠘⠟⠱⢛⡭⣒⣒⣻⠷⣽⣿⣿
⣿⣿⣟⠛⢋⣥⡤⡈⢆⢀⠔⣡⡤⣌⠉⠛⢿⣿⣿⣿
⣿⣿⡿⢡⡫⡪⡪⡺⠈⠈⠸⡫⡪⡪⣣⠀⠳⣬⣛⣿
⣿⣿⠁⠈⠪⠮⢊⣴⣶⣶⣦⡈⠪⠮⠊⠀⠀⢹⣿⣿
⣿⣧⡀⠪⣿⣷⠈⠻⠄⠼⢟⡁⠀⠀⠀⠀⠀⡀⢻⣿
⣿⣿⢁⣭⣩⠁⠀⠀⠀⡾⣻⢿⡆⠀⠀⠀⣰⣿⣿⣿
⣿⣿⣜⢿⣿⣇⠀⠀⠀⠈⠁⠉⠀⠀⢀⡀⢿⣿⣿⣿
⣿⣿⣿⣷⣝⣛⣤⣤⣀⠀⢀⣠⣀⠤⣿⣿⣾⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣿⣮⡻⠻⢏⣣⣿⣿⣿⣿⣿⣿",
    "⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⡿⢫⣶⣮⢻⣿⣿⣿⢿⣻⣭⣽⣶⣶⣯⣟⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣿⠏⡆⣿⣿⣿⢸⢟⣽⣾⣿⣿⣿⣿⣿⣿⣿⣿⢸⣿
⣿⣿⣿⣿⣿⣿⣿⣿⠣⣸⢱⣿⣿⢟⣴⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣟⣾⣿
⣿⣿⣿⣿⣿⢛⢿⢣⣇⡟⣼⡿⣫⢢⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣟⣾⣿⣿
⣿⣿⣿⣿⣿⣷⣳⡜⣼⢃⣭⢞⣵⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⢯⣾⣿⣿⣿
⣿⣿⣿⡿⣫⡭⣣⣿⡷⣫⣥⡻⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⡿⣼⣿⣿⣿⣿
⣿⣿⣿⣇⠓⡸⡿⣿⢸⣯⣩⣿⢸⣿⣿⣿⣿⣿⣿⣿⣿⣿⣳⣿⣿⣿⣿⣿
⣿⣯⣒⠭⡣⠈⠊⠘⠑⠮⢍⡁⢞⢿⣿⣿⣿⣿⣿⣿⣿⢧⣿⣿⣿⣿⣿⣿
⣿⣟⠭⠭⠤⡂⣿⣿⣇⠭⠥⠬⡘⡄⣭⣭⣶⣶⣶⣮⣕⢿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⡿⠿⣂⡹⣿⣿⠫⢕⣫⡼⢱⣿⣿⣿⣿⣿⣿⣿⣧⢻⣿⣿⣿⣿⣿
⣿⣿⣿⣮⣭⣶⣶⡝⠿⠿⠿⠛⢁⣌⢿⣿⣿⣿⣿⣿⣿⡟⣼⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⢫⣾⣷⣶⣿⣷⡜⣿⣷⣝⠿⣿⣿⣿⣿⡣⢿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⡜⣿⣿⣿⣿⡿⣱⣿⣿⣿⣿⣶⣶⣶⣶⣝⢷⣮⣝⢿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣮⣝⣛⣭⣾⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣷⣝⣛⣣⣿⣿",
    "⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⠿⣛⣛⡻⢿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⡿⣱⢿⣿⣿⢿⣦⠙⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⢇⣏⣸⣿⣏⣸⣿⡇⠸⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⢸⣏⠒⠀⢈⣿⣿⠃⠀⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⠈⠫⡻⡻⠻⠛⠁⠀⠀⠌⠳⠛⢟⠻⠿⣿
⡿⠟⠁⠁⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠈⢊⠠⠡⡛⢾
⣏⠟⠁⠄⢂⡀⠦⢀⠈⢀⠁⢑⣄⡔⢠⠎⡍⢆⣮⣾
⣿⣿⣷⣵⣦⣮⣞⣦⣋⣩⣵⣧⣽⣾⣾⣶⣾⣿⣿⣿",
    "⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⠿⠿⢿⣿⣿⣿⣿⣿⣿⠿⠿⠿⢿⣿⣿⣿⣿⣿
⣿⣿⣿⡿⣫⣶⣿⣿⣷⣮⡝⣿⣿⢫⣶⣿⣿⣿⣷⣮⢻⣿⣿⣿
⣿⣿⡿⣱⢹⣿⣿⣿⡿⢿⡿⠘⠃⢿⡿⢿⣿⣿⣿⠋⣇⢿⣿⣿
⣿⣿⠇⡿⠽⢿⣿⠩⣰⢟⣡⣤⣤⣈⠻⡦⢹⣿⣿⣹⣿⠸⣿⣿
⣿⣿⠀⠀⠐⠂⠉⠒⣱⣿⣿⣿⣿⣿⣷⡄⠊⠡⠒⠈⠋⠀⣿⣿
⣿⢏⠀⠀⠀⠀⠀⢰⣏⠻⣿⣿⣿⡿⠟⣿⡄⠀⠀⠀⠀⠀⡨⣻
⣟⠀⡰⠀⠄⠀⠀⢼⣿⠐⣿⣿⡯⢠⣾⣿⣧⠀⠀⠠⠀⢆⠀⣻
⣯⢝⡘⣀⢄⢁⢀⣷⣾⢖⡛⠻⢧⣼⣯⣵⠞⠀⡈⡠⣀⢃⡫⣽
⣿⡩⠰⢤⢠⠀⠑⢈⢛⠂⠀⠀⠀⠛⠋⡀⡀⠊⠀⡄⡤⠆⢍⣿
⣿⣻⣿⢇⣦⢧⢎⢀⡰⡠⡢⠐⠂⢔⢄⢆⡀⡱⡼⣴⡸⣿⣟⣿
⣿⣿⣿⣿⣿⣭⢮⣞⣾⣺⣴⢮⡵⣦⣗⣷⣳⡵⣭⣿⣿⣿⣿⣿",
    "⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⢟⢿⣿⣿⡟⡝⠿⠛⠻⣿⣿⣿
⣿⣿⣿⡇⠀⢀⡈⠉⠸⡘⣵⣶⡜⡇⣤⣦⠀⣿⣿⣿
⣿⣿⣿⣷⠀⠹⣽⣾⢿⡶⡝⣿⢇⣷⣽⡃⣸⠿⣛⢿
⣿⣵⣒⣒⠥⣸⣏⠟⠼⠇⢵⣶⡿⡅⣮⢳⡐⠉⢶⣿
⣿⣿⣿⡿⠇⣿⣿⢱⠿⣿⣷⣿⠷⠧⢝⣿⠣⢄⡀⢻
⣿⡫⢕⣪⣵⡸⣿⣧⣗⣐⠴⠶⢟⢊⣪⣵⣷⠀⠈⢱
⣿⣿⣿⣿⣿⣷⢡⣿⣿⣿⡿⣹⣿⠃⣿⠿⣣⣦⢄⣾
⣿⣿⡿⠿⣛⣫⡈⣿⣿⡿⣱⣿⡏⢀⣒⣛⠫⠵⣿⣿
⣿⡱⠚⠉⠀⢙⣋⣤⣍⣃⡻⠻⢟⣜⣛⠁⠈⠉⢈⣿",
    "⡟⠛⠿⢿⣿⣿⣿⣿⣿⣿⣿⣿⡿⠟⢿⣿⣿⣿⣿⡿⣛⣭⣭⣛⢿⣿⣿⣿
⣿⡌⢆⡀⠀⢉⣛⣛⣛⡛⠉⠀⢀⠀⣾⣿⣿⣿⣿⢱⣿⡿⢿⣿⣧⢻⣿⣿
⣿⣿⡜⢠⣾⠟⡻⣿⣿⡿⣦⢰⠏⣼⣿⣿⣿⣿⣿⡸⣿⡶⠀⠹⣿⡇⣿⣿
⡟⣛⠇⡇⢹⣮⣴⠟⢩⣄⣿⢇⠬⢝⡻⣿⣿⣿⣿⣷⣤⣀⣠⡄⣿⣿⢸⣿
⣿⠶⠍⢠⣮⠛⢿⣼⡬⣾⣟⣒⠭⠵⣿⣎⢿⣿⣿⣿⣿⣿⣿⣷⢹⣿⡎⣿
⣷⡭⢍⡨⢛⢢⣚⣛⠕⡳⢔⡲⢭⣭⣾⣿⣎⠿⠿⣿⣿⣿⣿⣿⢸⣿⡇⣿
⣿⣮⣵⣾⣿⣷⢨⣵⣿⣿⣷⣮⣵⣿⣿⣿⣿⣸⣿⣶⣭⡻⣿⡇⣿⣿⢱⣿
⣿⣿⣿⣿⣿⣿⣧⢻⣿⢿⣿⣿⣿⣿⣿⢿⣿⣿⡿⣛⣿⣿⣎⢇⣿⡏⣾⣿
⣿⣿⣿⣿⣿⣿⣿⣧⢻⣷⣮⠹⣿⣿⣿⡎⣿⡟⣼⣿⣿⣿⣿⡜⣿⢱⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣧⢻⣿⣧⢻⣿⣿⣧⢻⢱⣿⣿⣿⣿⣿⡇⡟⣼⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣿⣧⢻⣿⣆⢿⣿⣿⡜⠈⣿⣿⣿⣿⡿⠸⣱⣿⣿⣿
⣿⣿⣿⣿⣿⡿⠿⠿⠿⠿⠎⣿⣿⡌⣿⣿⣧⠀⠻⣿⣿⠟⢁⣴⣿⣿⣿⣿
⣿⣿⣿⣿⠏⠘⠿⠟⠱⢶⣦⣻⡟⠵⣾⣿⡶⠄⡰⠶⠷⠶⠖⠙⢿⣿⣿⣿
⣿⣿⣿⣧⣫⣥⣤⡼⣃⣀⢖⣀⡀⢖⣀⢖⣐⠆⡇⢟⣀⣘⡳⢠⣓⣹⣿⣿",
    "⣿⣍⠊⠁⠘⣋⣉⠉⠙⠻⢿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⡿⣣⣴⣿⡟⡵⣿⢇⡄⢠⣢⣍⣉⠛⠻⣿⣿⣿⣿
⡿⣹⣿⠿⢿⣷⡭⢕⣫⡕⠈⠛⠿⣿⣿⣷⡈⢿⣿⣿
⡇⡟⡵⣿⢇⢏⣾⣿⣻⣿⣿⣷⣦⣄⠉⢻⣷⡘⢿⣿
⡗⡱⣭⣵⣇⠾⣿⣾⣿⣿⣿⣿⣿⣿⣧⠀⢻⣿⠀⣿
⣷⠹⣌⡙⠻⠇⢿⣿⣿⣿⣿⣿⣿⣿⠏⠀⠀⣿⡆⢸
⣿⡇⠹⣿⣧⣠⡈⢿⣿⣿⣿⣿⡿⠋⠀⢀⣾⣿⠃⢸
⣿⣿⣦⣀⡉⢿⣿⣷⣭⣛⣋⡉⠀⣀⣴⣿⡿⠃⠀⣼
⣿⣿⣿⡿⠿⢂⠛⠿⣿⣿⣿⣿⣿⡿⠟⢋⣠⢀⣾⣿
⣿⣟⠡⠖⠿⠟⠿⠒⢀⣨⣭⣥⣤⡀⠺⠟⠻⠗⠮⢻",
    "⣿⣿⣿⣿⣿⢿⣿⣿⣿⣿⢙⢿⡿⣫⢍⢫⠖⣈⢣⠎⢿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⢰⡹⣿⣿⣿⠘⡵⣆⠇⠛⠊⠊⠉⠈⢸⢸⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⡜⣿⣮⡛⣫⣜⣴⣶⣤⣄⠀⢀⡀⠰⢿⣦⠻⣿⣿⣿⣿⣿⣿
⣿⣏⢝⡻⢿⡇⣿⣿⣿⠫⣻⢟⠡⢦⣿⠇⢸⣿⠆⠸⣿⣷⡹⣿⣿⣿⣿⣿
⣿⣿⣎⢿⣷⣶⣩⠍⢍⣽⣛⡳⠶⠟⠋⠀⢀⣤⣶⣄⢿⣿⢇⣿⣿⣿⣿⣿
⣿⣿⣿⣷⣝⡛⠷⣾⡟⣱⢿⣟⣷⡆⠀⢀⣼⣿⣿⣿⠟⢡⣿⡹⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣷⣦⣌⢿⣿⣿⣿⣿⡄⠀⢻⣿⣿⣿⣆⠹⡇⡇⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣿⡸⣿⣿⣿⡿⠋⠀⢀⣿⣿⣿⣿⡆⢸⣇⢿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⠿⣛⣒⣭⡋⠁⣴⣾⣿⣿⣿⣿⣿⡿⠀⢿⢸⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣑⣫⠝⠥⠒⠁⠀⠈⢿⣿⣿⣿⣿⢻⣦⣤⡀⠸⣿⣿⣿
⣿⣿⣿⣿⣿⣿⡿⢫⣴⣾⣿⣿⠇⠀⠀⠀⠈⠉⠋⠁⠻⢿⣿⣿⣷⡌⢻⣿
⣿⣿⣿⣿⣿⣿⣧⡘⠋⠉⠉⠀⠀⠀⠀⠀⠒⠦⢰⣶⣶⣤⡈⠙⠋⠀⣸⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣿⣶⠶⢖⣒⣦⢤⣤⡄⢠⣿⣿⣿⣿⠿⢀⣀⡰⢿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣿⣷⣯⣵⣮⣒⣭⣋⣴⣿⣿⣿⣿⡱⣛⣁⠻⣈⡳⣹",
    "⣿⣿⣿⣿⣿⣿⠿⢿⣿⣿⣿⣿⣿⣿⠿⠿⣿⣿⣿⣿
⣿⣿⣿⢟⡵⣒⡻⣷⡮⢻⣿⣿⢏⣶⡿⢛⢦⡙⣿⣿
⣿⣿⢣⡟⣼⣿⣧⠉⡀⣼⣿⢟⠌⢛⣵⣿⡇⣿⢸⣿
⣿⣿⡜⣇⠙⡿⣣⠾⣶⣶⣶⡾⠶⣜⢿⡟⣸⠛⣼⣿
⣿⠿⣷⡹⡆⣼⡇⡟⢸⣿⡏⡘⣿⢸⣷⣼⠇⢰⣿⣿
⢱⠛⡎⣷⢹⣿⣿⢣⣰⣆⡝⣶⣶⣿⣿⡏⢰⣿⣿⣿
⣷⡅⡇⣇⢿⣿⣿⣷⣶⣶⣶⣿⣿⣿⡟⠀⣸⣿⣿⣿
⣿⣷⡹⣜⠮⢻⡝⠻⠿⠿⠿⠿⣛⣉⠀⢰⣿⣿⣿⣿
⣿⣿⡿⠶⢄⣀⡿⢀⣠⣾⣿⣿⣶⣝⡳⢄⠻⠿⣿⣿
⣿⣿⣜⣛⣭⣭⣕⣨⣿⣿⣿⣿⣿⣿⣕⣪⣭⡢⠄⢈",
    "⣿⣿⣿⣿⢟⣭⣶⣶⠉⠻⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⡿⣫⣶⣌⠙⢿⣿
⣿⣿⣿⣧⡻⠿⢟⡉⡀⠀⢹⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⡇⠹⢿⡟⠀⢀⣿
⣿⣿⣿⣿⣿⣿⣿⢣⡁⠀⢾⣿⣿⣿⣿⣿⠟⠙⣿⣿⣿⣿⠀⢠⢰⣶⣿⣿
⣿⣿⣿⣿⣿⣿⡟⣼⡇⣼⠀⢛⣵⡹⡛⢃⣾⢷⡘⢿⣿⢏⣦⠀⢀⣿⣿⣿
⣿⣿⣿⠿⢟⣛⢣⣿⣼⣯⣴⣿⣿⣷⣷⠿⢎⣎⣛⣲⣶⣿⡟⠀⣼⣿⣿⣿
⣿⣿⣿⣷⡹⣿⣸⣿⠿⣿⣿⣿⣿⢿⣿⣯⣭⡹⢕⣾⣿⣏⠀⠘⠿⢿⣿⣿
⣿⣿⣿⡿⣫⢾⣿⣿⣧⢲⢙⢿⣿⣮⡛⡍⢰⢞⣼⣿⣿⣿⠿⣛⣢⣴⣾⣿
⣿⣿⣿⠖⣂⣛⠿⣿⣿⣷⡖⡕⣶⢲⣭⢲⣶⣿⣿⣿⣟⢿⣿⣮⡻⣿⣿⣿
⣿⣿⡇⣾⣿⣿⣿⣎⢿⣿⣿⣮⣭⣭⣵⣿⣿⣿⣿⣿⣿⣷⡈⢤⣴⣾⣿⣿
⣿⣿⣧⢻⣿⣿⣿⣿⡜⢛⣿⣿⣿⣿⣿⣿⣿⣷⡝⠻⢏⠩⣥⣼⣿⣿⣿⣿
⣿⣿⣿⣷⣌⡻⣿⣿⣷⡙⠻⣿⡿⠁⡻⣿⠛⢿⡿⠀⠠⣤⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣮⣙⣋⣴⣿⣮⣠⣾⣿⣦⣾⣷⣦⠀⠄⠀⢠⣭⢻⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣷⣆⢀⣾⣿⣧⢻⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣇⠿⠿⢟⣼⣿⣿",
    "⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⢟⣯⣭⣭⣟⡻⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⡿⠛⠈⠙⠛⠱⠂⠙⣒⣭⣿⣿
⣿⣿⣿⣿⣿⣿⡟⠅⢠⣄⡪⠉⠢⠀⠀⢺⣿⣿⣿⣿
⣿⣿⣿⡿⠿⠿⢷⡁⠉⠛⠿⣿⡶⠀⠀⠀⢿⣿⣿⣿
⣿⣿⣱⣿⣿⣿⢷⠍⡁⣀⣠⣾⣖⣀⡀⠀⠈⣿⣿⣿
⣿⡇⡿⡿⠋⠀⠀⣾⣿⣷⣶⣿⣿⣭⣍⠓⠀⣿⣿⣿
⣿⣷⣾⠆⠀⠀⠀⠸⣿⣿⣿⣿⣿⣿⠏⠃⢀⣿⣿⣿
⣿⣿⡟⠀⠀⠀⠀⠀⠈⠁⠙⢿⠛⠉⠀⠀⣾⣿⣿⣿
⣿⣿⣇⠀⠀⣀⠀⠀⠀⠀⠀⠠⡂⠀⠀⠰⣿⣿⣿⣿
⣿⣿⣿⣆⠙⠛⠞⠏⠇⠞⠟⠟⢣⡐⠿⠳⣸⣿⣿⣿",
    "⣿⣿⣿⣿⣿⣿⠿⡛⣻⢿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⢫⣫⣾⣬⣵⣷⣶⡝⠋⠩⡻⢛⡋⢙⣻⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⠇⠙⠛⠫⠍⡐⣎⠉⠀⠀⢔⣵⣿⣚⡻⢿⣿⣿⢙⢿⢋⢿⣿⣿⣿
⣿⣿⢩⠮⢴⣿⣦⣀⠀⢙⣈⠀⢶⣿⣿⣿⣟⠴⣿⢟⣥⣿⣶⣿⣬⣖⢬⣿
⣿⣿⣄⠆⣄⠖⣉⠻⢿⡿⠿⣷⣦⢝⣿⣿⣿⢧⡟⣾⣿⣿⣿⣿⡟⣿⡎⣿
⣿⣿⡿⢗⡘⢿⣿⣷⣶⣶⣿⣿⣷⡿⣿⣿⣕⢿⢸⣿⣿⣿⣿⡝⣡⣿⢇⣿
⣿⢏⣾⣿⣿⣠⣶⣮⣿⣮⣛⣣⣭⠾⠊⠉⠀⠈⠎⡿⣿⣿⡟⣸⣿⢫⣾⣿
⣿⡼⣿⣿⣿⣿⣿⣿⣿⣿⣿⡻⠿⠛⠁⠀⠀⠀⠀⠀⠁⠋⠀⢸⣇⠻⠟⣿
⣟⠿⣹⢻⣿⣿⢏⣿⣿⣏⢿⣿⠟⠋⠁⠀⠀⠀⠀⠀⠀⠀⠠⢷⣭⣭⣾⣿
⣿⣷⢶⠀⢻⠏⢾⣿⣿⡟⠈⠇⠀⢠⣶⡄⠀⠀⠀⠀⢠⣶⢣⡿⡉⡿⣿⣿
⣿⣿⢰⡄⠈⠀⠈⡟⠛⠀⠀⢠⢣⠋⠁⠀⠀⠀⠀⢠⣿⢃⣵⣾⢣⢇⣿⣿
⣿⣿⣎⢿⡄⠀⠈⠀⠀⠀⣴⡟⣌⣀⠀⠀⢀⣀⣴⣿⠷⢟⣫⡵⣫⣾⣿⣿
⣿⣿⣿⡮⣃⢀⠄⣀⠀⢘⡝⣥⠍⣛⢟⡛⢿⣿⡿⠿⠟⠋⣵⣾⣿⣿⣿⣿
⣿⣿⣿⡰⠹⠻⠸⠱⠰⠿⣁⠿⠸⠇⠿⠿⠶⠄⢂⣤⣴⣿⣿⣿⣿⣿⣿⣿",
    "⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⠟⠛⠛⠻⢿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⡿⠯⠕⣀⣀⠐⠬⠔⠙⢿⣿⣿⣿
⣿⣟⣯⣽⡻⣿⡟⠀⠀⣈⣒⣒⣁⣀⠀⠀⠀⢻⣿⣿
⣿⢸⣿⢿⣷⠙⠀⣰⡿⣫⣗⣒⢯⡻⣷⡄⠀⠀⢻⣿
⣿⣯⢿⣎⢿⣇⠀⣿⣹⣏⣟⠿⣣⡿⣽⣿⠀⠀⢀⣿
⣿⣿⣷⣝⡷⡍⢄⠹⢷⣝⡾⣭⣯⣿⣿⠏⠀⢀⣾⣿
⣿⣿⣿⣿⣿⣷⣶⣵⣬⡙⠛⠛⠛⠉⠁⢀⣴⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⠋⠁⢀⣾⣿⣿⣿⣧⠀⠙⢿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣷⣶⣿⣿⣿⣿⣿⣿⣷⣤⣾⣿⣿",
    "⣿⣿⣿⣿⣿⣿⡿⡫⢉⠉⠻⣿⣿⣿⣿⡿⣛⣛⠛⢿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣧⠣⡀⠌⠀⠘⠛⠿⠏⡎⠀⠐⢱⠀⢹⣿⣿⣿
⣿⣿⣿⣿⣿⣿⠟⠁⢀⣨⣤⣐⠀⠀⠀⠈⠒⠒⠁⣠⣾⣿⣿⣿
⣿⣿⣿⣿⡟⠁⣠⠞⠋⣉⣉⣙⠻⣦⡀⠀⠀⠀⢀⣈⠙⢿⣿⣿
⣿⣿⣿⡟⠀⡜⢁⠔⠋⠉⡉⠛⢷⡌⠻⡄⠀⣠⢫⣭⣅⢤⡙⢿
⣿⣿⣿⠀⢸⣰⠃⣠⠞⣿⣿⣦⠀⢻⡄⢸⠸⣿⣼⣿⣿⣮⡿⣸
⣿⣿⣿⡀⠘⣿⡀⠻⣦⡈⠉⢁⣠⠞⢀⡞⠀⠈⠛⠛⠋⠁⢰⣿
⣿⢟⢱⣶⢄⠈⠻⢦⣀⠉⠉⣉⣠⣴⠟⠀⠀⠀⠀⠀⠀⢀⣼⣿
⣿⡜⣷⣶⡷⠑⢀⣤⡈⠉⠛⠛⠉⠁⠀⠀⠀⢀⣠⣶⣾⣿⣿⣿
⣿⣿⣶⣭⡤⠔⠛⠋⠁⠀⢀⣶⣶⡆⠀⠀⠚⠿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⡏⠀⡚⠁⠀⠀⢀⣾⣿⣿⣷⡀⠀⠀⠀⠀⠤⡙⣿⣿⣿
⣿⣿⣿⣿⣦⣤⣤⣤⣶⣿⣿⣿⣿⣿⣿⣦⣄⣀⣀⣀⣀⣼⣿⣿",
    "⣿⣿⣿⣿⣿⣿⣿⣿⠟⠛⠛⠛⢿⣿⣿⣿⣿⣿⡿⠿⢿⣿⣿⢟⠻⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⢣⣶⠆⢠⡀⠀⢻⣿⣿⣿⠋⠀⡀⣄⠈⢣⡿⣸⡎⢻⣿
⣿⣿⣿⣿⣿⣿⡿⠈⠻⣤⣾⣿⠆⠈⠉⢀⠀⡀⠣⣠⡿⢃⢸⣇⣿⡇⣇⢿
⣿⣿⣿⣿⣿⡟⠀⠀⠀⠀⠉⠀⠀⠀⠀⣀⣤⣤⣄⡀⠀⢈⣼⣿⣿⠿⠁⣼
⣿⣿⣿⣿⡟⠀⠀⠀⠀⠀⠀⠀⠀⠀⠚⠋⠒⠀⠀⢩⣴⣿⣿⣿⣿⠇⣴⣿
⣿⣿⣿⣿⠁⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠿⠿⠿⠛⢡⣾⣿⣿
⣿⣿⣿⣿⡄⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⡀⣤⢰⣾⡆⠸⠿⣿⣿
⣿⣿⣿⣿⣷⠀⠀⠀⠀⠀⠀⠀⠲⡰⣦⡺⠦⠴⢟⣡⡟⣼⡿⠁⡸⣿⠆⡝
⣿⣿⣿⣿⣿⣧⠀⠀⠀⠀⠀⠀⠀⠱⣝⡻⠿⠿⠟⣫⣾⠿⠁⠀⢿⣶⣿⢇
⣿⣿⣿⣿⣿⣿⣧⠀⠀⠀⠀⠀⠀⠀⠉⠻⠿⠿⠟⠋⠁⠀⠀⠀⠀⣭⣵⣿
⣿⣿⣿⣿⣿⣿⠏⠀⠀⠀⠀⠀⠀⣴⣶⣶⣶⣶⣦⡀⠀⠀⠀⠀⣰⣿⣿⣿
⣿⣿⣿⣿⡿⠋⠀⠀⠀⠀⢀⣠⣾⣿⣿⣿⣿⣿⡏⠀⠀⠀⠀⠺⣿⣿⣿⣿
⣿⣿⡿⠋⠀⠀⠀⠀⠀⢰⣿⣿⣿⣿⣿⣿⣿⣿⣿⣷⣤⣀⣀⣀⣼⣿⣿⣿
⣿⣿⣄⣀⣀⣀⣀⣤⣴⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿",
    "⣿⣿⣿⣿⣿⣿⡿⣛⢿⣿⣿⣿⣿⣿⣿⢿⡻⣿⣿⣿
⣿⣿⣿⣿⡿⣨⢳⡹⣷⣿⣭⣭⣽⣿⣞⠵⡆⣿⣿⣿
⣿⣿⣿⡟⣼⢏⢞⣵⣿⣿⣿⣿⣿⣿⣿⣿⣦⢻⣿⣿
⣿⣿⣿⢸⣿⡸⠜⢿⣯⡻⣿⣿⢟⣵⣾⣿⣿⢇⡻⣿
⣿⣿⣿⣇⢿⡱⣿⣆⠙⢷⣿⣿⡾⠟⠛⢉⣴⣿⡿⢎
⣿⣿⣿⠿⢮⠫⢶⡖⠄⣈⣚⡊⠀⠀⣤⠉⢩⡅⡸⣿
⣿⣿⣿⡜⣷⢸⣷⢹⣿⡶⣝⢿⣿⡆⢿⣇⣿⣇⣿⡽
⣿⣿⣿⣷⢹⣿⣿⠈⣓⣙⣢⣭⣴⠄⠈⣿⣿⣿⢸⢇
⣿⣿⣿⡿⣘⢿⢇⠇⠙⠿⠿⠿⠋⠀⠀⢟⣛⠿⣑⣽
⣿⣿⣿⣷⣭⣬⣾⣿⣿⣿⣿⣷⣶⣶⣶⣜⣫⣶⣿⣿",
    "⡟⣵⣮⢻⣿⣿⡿⢿⣿⣿⣿⣿⣿⣿⣿⣿⣿⠿⣿⣿⣿⣿⣿⣿
⡸⣿⡿⣸⣿⣿⣧⢳⣝⠿⣿⣿⣿⡿⢟⣫⡵⣣⣿⣿⣿⣿⣿⣿
⡷⣙⡱⢎⣿⣿⢟⠃⢿⣿⣶⣭⣵⣾⣿⠋⢸⣿⣿⣿⣿⣿⣿⣿
⡘⢛⠋⢈⢋⢆⠛⠀⠸⣿⣿⣿⣿⣿⠿⠂⠈⢉⡉⠙⠛⢿⣿⣿
⠱⠶⠆⢸⣦⡄⠀⢾⡇⡝⢿⡿⡛⣵⢠⣶⡄⠀⠞⢀⣠⣾⣿⣿
⣷⢸⡄⡲⣝⢵⢏⣴⢍⡈⣸⡇⡭⠕⠉⠁⠀⣀⢀⡹⣿⣿⣿⣿
⣿⣷⣾⣜⠾⣣⡿⣱⢋⠀⢻⡗⠁⠈⢲⡄⣾⣿⣎⠓⢹⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣇⣣⣶⣆⢲⢲⠲⠲⠀⢭⣘⢭⡶⠟⣡⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⢟⡵⠂⡩⢀⡈⢻⣿⠟⣠⢖⣫⠭⠭⠻⣿
⣿⣿⣿⣿⣿⣿⣿⢣⣋⠠⣊⡺⠋⠀⢉⣁⣤⠁⣾⠃⣼⣿⣷⣿
⣿⣿⣿⣿⣿⣿⣿⣮⢃⣾⣿⡟⠀⢀⠻⠟⠃⢀⣨⡧⠘⣿⣿⣿
⣿⣿⣿⣿⣿⣿⠫⢑⡋⠝⣛⡠⢰⣿⣷⣦⣤⣉⣁⣤⣾⣿⣿⣿",
    "⣿⣿⣿⣿⠿⢟⡻⡿⣫⣭⣝⢿⡿⣫⣵⡶⣒⠭⡛⣵⡎⡿⠿⣿⣿⣿⣿⣿
⣿⡿⣛⠃⣿⡇⠕⠚⠿⠿⣛⣼⣧⡻⠿⣱⡱⠶⣄⠉⠁⢸⡿⠘⡻⣿⣿⣿
⡫⠥⠻⠀⠉⠀⠐⣛⣢⣮⣛⠿⣿⣿⡿⠿⣛⣵⣦⡤⠀⡀⠀⠀⢺⣿⣿⣿
⣿⡿⣣⣦⠀⠀⠸⠜⣿⡿⣫⣶⣶⣶⣾⣿⣿⠿⠋⣠⣤⡹⣷⡄⠀⠙⢿⣿
⣿⡑⠛⠁⠀⠀⠶⠀⠘⢳⣿⣿⣿⣿⣿⣿⠃⠀⠈⣥⡀⠈⣈⣀⠀⡀⣾⣿
⣿⣿⣶⣦⣭⣒⠄⠀⣸⡌⢿⣿⣿⣿⡿⠃⢠⣶⣦⠉⠀⠀⣉⣭⣵⣾⣿⣿
⣿⣿⣿⣿⣿⣿⣏⠾⣿⡼⢆⡜⣿⢡⣰⠇⠈⠻⠋⠀⢠⣾⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⡿⠿⠆⠈⠃⣦⣿⡀⠀⠀⠀⠀⠀⢀⣾⣿⣿⣿⣿⣿⣿⣿
⣿⢏⢿⣿⢫⣵⣾⣿⣿⠶⠆⠹⡿⡇⠀⠴⠾⢿⣿⣷⣮⡻⢿⣿⢩⠻⣿⣿
⣿⣜⠷⣶⣿⣿⡟⣭⣶⣿⡷⠔⠓⠃⠀⠀⠀⢴⣎⢿⣿⣿⣷⣶⣿⡿⢪⣿
⣿⣷⣭⣛⣫⠍⣬⡍⠩⢵⡶⠧⠀⣀⠀⠀⠀⠀⠀⠁⠙⠻⠿⠿⣛⣛⣵⣿
⣿⣿⣿⣿⡿⣠⣀⡀⠀⢴⣾⣿⣷⣝⠃⢀⣾⣿⡷⣀⠛⠀⠙⣿⣿⣿⣿⣿
⣿⣿⣿⢟⡱⢟⡻⡿⠀⠨⣻⣿⣿⣿⣿⣿⣿⣿⢇⣿⣿⠷⠀⢹⣿⣿⣿⣿
⣿⣿⣧⣫⣥⣛⣥⣤⣶⣿⣿⣿⣿⣿⣿⣿⣿⣿⣮⡱⢆⣤⣜⣓⣹⣿⣿⣿",
    "⣿⣿⣿⣿⣿⣿⣿⣿⠱⢶⡅⠊⠈⢿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⠋⣶⡿⠷⢝⠄⠀⠴⠙⢫⣭⣝⢿⣿
⣿⣿⣿⣿⣿⡇⢸⣿⠈⠹⢸⣷⣾⠈⠹⡈⠉⢉⡸⣿
⣿⣿⣿⠿⣛⣓⡀⠻⡿⠻⣿⠿⠿⠿⠿⠟⡈⣿⣧⢻
⣿⣿⢱⣿⣿⣿⡿⣦⣈⠀⠀⠐⠒⠂⠀⢀⣼⣿⠏⣸
⡿⣣⣿⡿⠋⣁⢀⠼⠿⠿⠶⣦⡤⠤⠞⠿⠛⢁⣴⣿
⣜⠟⠃⣰⣿⡟⣼⠭⠭⠭⣽⣿⣿⡭⠥⢠⣶⣿⣿⣿
⣟⠉⠩⠵⠖⢸⣿⣿⠿⠿⠿⠿⠿⣿⣿⡜⣿⣿⣿⣿
⣿⣿⣷⣦⣤⣌⠛⠧⠀⢠⣤⣴⣦⡈⠛⢿⣜⠿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣄⣠⣿⣿⣿⣿⣿⣦⣄⣉⣀⣼⣿",
    "⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣿⡿⡛⡍⡭⢙⡛⢿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⢟⡸⠐⢱⠣⢊⣴⣀⠉⠻⡿⠿⠿⠿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⡟⠤⡈⢂⠀⣴⠫⢶⣦⢱⡀⠀⠀⠀⠠⡀⢉⢿⣿⣿⣿
⣿⣿⣿⣿⡿⠟⠛⣵⣝⣢⣾⣿⣿⣄⣡⣵⠟⢸⠀⠀⡠⡪⡪⡺⣧⢻⣿⣿
⣿⣿⡿⣫⣾⣷⡄⠙⠛⢛⣛⣛⣭⣭⡭⠥⠔⠁⠀⠀⠳⣱⡕⣵⢹⣧⢻⣿
⣿⣿⠁⣻⣏⢿⡇⣷⡄⠀⢀⣀⣀⣀⠀⠀⣠⠖⢤⡄⠀⠈⠻⣸⣷⣿⠊⣿
⣿⣿⡀⠱⡹⣎⠿⣜⢿⣦⠈⠙⠛⠛⠓⠘⣱⣷⣾⡟⢀⢴⣺⢏⡿⢃⣼⣿
⣿⣿⣷⣄⠈⠒⠑⢮⣿⣿⣮⡭⠶⠮⣽⡿⠟⣫⣥⣴⡷⡛⠕⢋⣴⣿⣿⣿
⣿⣿⣿⣿⣿⣶⣤⡀⠈⠉⠓⠚⠋⢉⣁⠀⢾⣿⣿⠟⢉⣐⠺⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⡿⣠⣀⠀⠐⠬⣛⣛⣛⠄⠀⠀⣰⣿⢿⣿⣮⢻⣿⣿⣿
⣿⣿⣿⣿⢟⣛⠻⢱⣿⣿⣿⣶⣄⠀⠀⠀⠀⠀⠀⠈⢠⣿⣿⣿⢃⣿⣿⣿
⣿⣿⡿⠫⠾⠋⠀⣿⣿⣿⣿⠿⣫⣶⣶⣶⣾⣿⠿⠁⠀⠉⠛⢡⣾⣿⣿⣿
⣿⣏⠀⠀⠀⢀⣀⠈⠉⣁⣠⣼⣿⣿⣿⣿⣿⣿⡀⠀⠀⠈⠉⠁⠈⣿⣿⣿",
    "⣿⣿⡿⠟⣋⣭⣭⡵⣲⣶⠎⡙⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⡟⣡⣶⣿⣿⣿⣿⠇⢀⠠⠞⠃⢸⣿⣿⣿⣿⣿⣿⣿⢟⣭⡻⡿⠿⣿⣿⣿
⡇⠻⢿⣿⠿⠛⠁⣤⣈⠀⢐⣢⣾⣿⣿⣿⣿⣿⣿⡿⠈⢿⣿⡸⣿⣎⢛⢿
⣿⢄⣀⣀⠀⠀⡀⠀⠉⣫⣶⣝⠿⠿⠿⣿⣿⡟⣭⣥⣤⠈⠛⠁⠈⠁⠘⠃
⢣⣿⣿⣛⣉⡀⠿⢂⣾⠿⠋⠉⠁⠀⢀⣤⡶⠈⡈⠉⠁⠀⠀⠀⠀⠀⢀⣼
⡈⠻⣿⣛⠋⠀⠀⠘⢁⣴⡾⠿⠿⢿⣦⠹⢡⣾⣿⣷⣄⠀⠀⢀⣴⣾⣿⣿
⣿⢢⣤⣀⠀⠀⡦⢰⡟⠟⣀⠛⣿⡆⣿⣷⠈⢿⣿⣿⣿⣄⣀⠉⠙⢿⣿⣿
⣿⣎⢿⣿⠇⠰⣥⣼⣿⣶⣥⣴⣶⣶⡿⠏⠀⣼⣿⣿⠫⣿⣿⣿⣦⠀⢻⣿
⣿⣿⣷⣤⣀⣀⣍⠻⠿⠛⠋⠉⠁⠀⠀⢀⣼⣿⡿⠟⠀⠙⠻⠿⠟⠀⠀⣿
⣿⣿⣿⣿⣿⣿⣿⡷⣂⡀⠀⠀⠀⠀⢶⣿⣿⠟⠈⠓⠤⣾⣿⣷⡄⣤⣬⢻
⣿⣿⣿⣿⣿⣿⡏⣼⣿⣿⣦⠀⠀⠀⠀⠀⠀⠀⠘⠛⠓⠒⠉⣻⠃⣨⣭⣾
⣿⣿⣿⣿⣿⣿⣧⠹⣿⠿⠋⠀⠀⠀⠀⠀⠀⠀⠀⠈⠃⣴⠟⠁⣠⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣷⣄⠀⠀⠀⣀⣼⣿⣦⣀⠀⠀⠀⠀⢠⣤⣾⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣿⣷⣶⣾⣿⣿⣿⣿⣿⣷⣄⣀⣠⣾⣿⣿⣿⣿⣿⣿",
    "⣿⣿⣿⣿⣿⣿⣿⡿⣫⣭⣭⣝⢿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⡟⣼⣿⣿⣿⣿⣧⢻⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⡇⡑⢈⣿⡑⢈⡿⡈⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⢸⣿⣿⣿⠟⡴⢁⣿⣿⣿⣿⣿⣿
⣿⣿⣿⡿⣫⠵⢦⢨⠶⠮⢡⠞⢁⣾⣿⣿⣿⣿⣿⣿
⣿⣿⡏⢞⡛⠿⠃⠀⠉⠐⠁⠀⢾⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣷⣿⡿⠷⣦⣤⡄⠀⡀⠀⢀⢻⣿⣿⣿⣿⣿⣿
⣿⣿⣿⢏⢾⣿⣶⣭⣶⢸⡀⢀⣜⠷⣭⣛⠿⣿⣿⣿
⣿⣿⣵⣿⣷⣿⣿⣿⣿⣧⡻⣮⣝⣛⣒⣒⣭⣶⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣫⣶⣮⣽⣿⣿⣿⣿⣿⣿",
    "⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⡿⣛⡻⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣿⡿⣸⡿⠛⠘⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⠟⣫⠅⠀⠀⠙⣿⠇⣀⠀⠀⣠⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⡿⣱⢱⣿⠀⠀⢾⡟⣠⣾⣤⣷⡀⠙⢿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣇⢿⣧⢻⣆⠀⠀⢰⣿⣿⡿⢿⡇⠀⠈⣿⢟⣋⡉⠉⠙⠻⣿⣿
⣿⣮⣛⢷⣭⡳⠢⡸⣿⣿⣷⢞⡭⢤⡀⣰⣿⣿⣿⣷⡄⠀⠘⣿
⣿⣿⣿⣷⣮⡜⠤⠃⠛⠋⠁⠸⣄⣠⠇⣫⣭⣭⣭⣛⠁⠀⠀⢹
⣿⣿⣿⢟⣭⣶⣶⠶⠶⠤⢤⣤⣀⠀⠀⠙⠿⣛⣭⣥⣀⠀⠀⢸
⣿⣿⡏⣾⡟⠉⠀⣠⣴⣶⣦⡈⠙⠀⠀⠀⣿⣿⣿⣿⣟⠷⣠⣿
⣿⣿⣧⡻⣧⣀⠀⠙⠻⠿⠟⠋⠀⠀⠀⣸⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣮⣅⡀⠀⠀⠀⠀⢀⣀⣤⣾⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿",
    "⣿⣿⣿⣿⣿⣿⣿⡿⣋⣭⡛⠿⣫⣶⣶⣶⢶⣝⠟⠋⠉⠙⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⡿⠋⢀⣀⡀⠀⠀⢹⣽⣿⣿⣿⡟⠁⡠⡄⠈⢻⣿⣿⣿⣿⣿
⣿⣿⣿⣿⠟⢁⣾⡟⠁⠠⣤⡀⢸⣿⣿⣻⣿⣷⡿⠛⠁⠀⠀⢻⣿⣿⣿⣿
⣿⣿⡟⡁⠀⢸⣿⡀⢀⡀⠀⠉⢸⠟⠛⠛⠉⠉⠀⢀⣠⣤⣀⣼⣿⣿⣿⣿
⣿⣿⢡⣿⠀⠀⢻⡷⣈⠻⣦⣀⡀⠀⠀⠙⣷⡄⠀⠀⣿⣭⡩⣛⢿⣿⣿⣿
⣿⣿⡜⠿⠂⠀⠘⢇⢿⣰⠆⠉⠛⠒⠀⠀⠁⢀⣠⣾⣿⣿⣿⡸⣷⡹⣿⣿
⣿⣿⣷⣄⠀⠀⠀⢸⣷⣶⣿⣦⡘⠧⠿⣣⣾⣿⣿⣿⣿⣿⣿⡇⣿⡇⡹⣿
⣿⣿⣿⣿⣷⣦⡄⣿⣿⣟⣿⣿⣿⠀⠀⠉⠉⠉⠙⠻⣿⣿⣿⢱⡿⡸⠀⣿
⣿⣿⣿⣿⣿⣿⣇⢿⣯⣿⣻⣿⣿⡇⠀⠀⠀⠀⠀⠀⠈⠙⠁⠉⠁⠀⢠⣿
⣿⣿⣿⣿⣿⣿⡟⠈⢿⣯⣿⣿⣿⠇⢀⣀⡀⠀⠀⠀⢀⣀⣤⣤⣤⣴⣿⣿
⣿⣿⣿⣿⣿⠟⢁⣴⣦⡙⠳⠟⠋⠀⠘⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⠃⢠⣾⣿⣿⣿⣶⣄⣀⣠⡴⠿⠿⢿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣇⠀⠻⠿⠿⠿⠟⠛⠋⠉⠉⢠⣴⣶⣶⣶⠭⢝⣛⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣶⣤⣤⣤⣴⣶⣶⣾⣿⣿⣮⣭⣭⣵⣶⣿⣿⣿⣿⣿⣿⣿⣿⣿",
    "⣿⣿⣿⣿⣿⡿⠛⠋⣵⣶⡶⠂⠉⠛⢿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⠱⢆⠀⢸⣿⡇⠛⠄⠀⠀⠹⣿⣿⣿⣿
⣿⣿⣿⣿⠃⠀⠀⡀⣸⣿⣿⣄⠀⠀⠀⠀⠹⣿⣿⣿
⣿⣿⣿⣿⡜⣖⣪⣾⢟⠛⢟⢿⡷⣦⠀⠀⢀⣿⠿⣿
⣿⠿⢿⣿⣿⠐⢿⣿⣄⣀⣸⣾⣿⣾⡿⠀⣾⢱⡏⣼
⣧⣉⢳⢱⣶⣤⢀⣉⠩⣤⠍⣉⣀⠀⢠⣶⡶⠂⣷⢸
⣿⣿⡌⢆⠈⠉⣈⠏⢇⠀⡸⠹⢋⡀⠊⡏⠀⠰⢃⣾
⣿⣿⣿⣮⣅⣀⣨⣥⡲⠰⠒⣠⣍⣠⣤⣅⣄⣀⣾⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿",
    "⣿⣿⣿⣿⣿⣿⣿⡿⣟⡋⢱⣶⣶⢊⣍⠛⠿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⠋⠘⠋⢀⣿⣿⣿⠘⠟⠁⠀⠈⠻⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⠃⠀⠀⢀⡺⣛⠻⡿⣂⠀⠀⠀⠀⠀⠹⣿⣿⣿⣿
⣿⣿⣿⣿⢟⠀⢀⡴⣫⡀⠉⠀⣸⣜⢦⡀⠀⠀⠀⠀⠹⣿⣿⣿
⡟⣭⣭⣶⣯⣒⣭⣾⣿⡿⢆⣾⣿⣿⣷⣝⣓⠦⠤⢖⣋⠀⠉⠙
⣿⣦⣉⠉⠛⠛⠉⢛⠿⠜⢿⣿⡿⢟⣋⠉⠉⠉⠛⠛⠉⠀⣀⣴
⣿⣿⣿⣿⣶⡶⠂⠈⠙⠊⠀⠀⠚⠊⠁⠀⠀⠀⢶⣶⣶⣿⣿⣿
⣿⣿⣿⣿⡟⣴⣤⡠⠶⢶⣶⣤⣄⡠⢶⣶⡄⣮⡳⣝⢿⣿⣿⣿
⣿⢫⣭⡻⣷⣝⡛⠛⠛⠓⠶⠭⠛⠿⠷⣶⣶⡾⢟⡜⣎⢿⣿⣿
⣧⡻⢏⡻⣶⣭⠞⠀⡄⣿⡆⣾⡆⣀⢸⡄⣄⢀⢿⢱⣿⢸⣿⣿
⣿⣿⣿⣿⣷⡆⡇⣼⣿⡸⡇⣿⡇⡿⣸⡇⡏⡎⡎⣮⣛⣼⣿⣿
⣿⣿⣿⣿⣿⣿⣾⣿⣿⣧⣣⣿⣷⣵⣿⣜⣵⣿⣾⣿⣿⣿⣿⣿",
    "⣿⣿⣿⣿⣿⣿⣿⠿⢿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⢟⣫⣭⢶⡮⠲⢋⣡⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⡏⡾⠓⠉⢀⢠⣶⠿⢟⣛⣛⣛⠿⠿⣿⣿⣿⣿⣿⣿
⣿⡜⢤⡍⢶⡏⣶⣿⢪⣭⢻⢫⣶⣦⣌⠻⣿⣿⣿⣿
⣿⣿⣌⠻⡮⠋⣌⣝⢺⡿⣫⣥⣍⣿⣿⡆⢹⣿⣿⣿
⣿⣿⣿⣷⣤⡀⣿⣍⢏⡟⡟⣩⡿⣿⣿⣧⡸⣿⣿⣿
⣿⣿⣿⣿⣿⣷⡹⣮⣼⣿⣘⡫⣾⣿⠟⠈⠻⣮⣝⢿
⣿⣿⣿⣿⣿⣿⣿⣮⣒⠶⠶⠞⢋⣡⡄⣶⢦⣄⣹⡇
⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣷⡹⠆⠈⢉⣾
⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿",
    "⣿⢿⣿⣿⡝⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣻⡏⢿⣿⣟⢿
⢻⡇⣭⡸⢇⣿⣿⣿⣿⣿⣿⣿⠿⢿⣿⣿⣿⢇⣛⢥⣎⠿⣋⡸
⣌⢵⣿⣿⡱⠶⣹⡿⣛⢿⢫⣥⣿⣇⣍⣶⣅⡻⠟⢘⠇⠿⠿⢣
⣿⣮⢩⣛⢡⣿⣿⢻⣿⣷⠿⣿⢫⣶⡮⢻⣿⡯⡢⠸⣿⣷⡶⢹
⣿⢳⣟⣛⢴⣝⢑⢳⠟⣥⣿⣮⣭⣭⣾⣷⡝⣭⡪⠂⢙⡳⣶⢸
⣿⣯⣛⠫⣾⣿⣕⣿⣯⡟⣿⣿⣿⣿⣿⣟⣥⡻⣏⣄⠪⠅⠑⣿
⣿⣿⣿⣿⡠⢱⣧⣿⣿⠿⣿⡿⣽⣿⣿⡿⠿⣡⣿⢫⣥⠀⠀⢸
⣿⣿⣿⣿⣟⣬⡘⣿⣿⣿⣎⣣⣙⢫⣱⣾⣿⣿⣿⣿⡪⡂⠀⣸
⣿⣿⡿⣟⡩⠝⢗⠹⣿⣿⣟⠿⠿⠿⠿⠿⢟⣿⣿⣻⣬⡀⢠⣿
⣿⡿⠷⠉⣻⣷⢕⢤⣝⢿⢻⣿⣶⣭⡭⡭⣾⡿⠻⢟⣛⢧⢻⣿
⣧⣛⣛⡻⣿⡿⠟⣬⢻⣷⣦⣌⣊⠫⠋⢊⢈⣈⢴⡸⣿⢠⣝⢿
⣿⣿⣿⣿⣶⣾⣷⣶⣿⣿⣿⣿⣿⣿⣿⣿⣜⣛⣬⣭⣄⠿⢏⣾",
    "⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⢿⣻⣽⡶⠯⠱⣶⣶⣯⣽⡻⣿⣿⣿⣿⣿⣿⣿
⣿⡿⠿⢿⠟⠡⣻⣽⣶⣿⣿⣿⣷⣮⡙⢵⣶⣶⣝⢿⠿⠿⣿⣿
⡏⣾⣟⣓⠀⣾⣿⣿⣿⣿⣿⣿⣿⣿⣿⠐⣴⣶⣶⡔⣾⣿⣎⢿
⡇⢿⣯⡍⡄⣿⣿⣿⣿⣿⣿⣿⣿⣿⠟⣸⡰⠾⣿⡿⣸⣿⡿⣸
⣷⣕⢰⣾⣷⣌⠛⣛⣭⣭⣭⣍⣉⠁⣾⣿⣧⣛⣛⣵⠰⠖⣼⣿
⣿⡟⣵⣮⣭⡁⡰⣿⣿⣿⢟⣛⢿⣦⠹⣿⣿⣿⣿⣿⠀⣾⢸⣿
⣿⣧⠙⠿⠿⠃⢂⣿⣿⣣⡝⢟⣼⣿⡇⠙⠿⠿⠛⠁⠘⢁⣾⣿
⣿⣿⣷⣄⠀⠘⢛⠛⠛⠛⢒⣛⣯⣾⢇⣤⣄⠀⠀⢰⠟⣸⣿⣿
⣿⣿⣿⡿⣤⣶⣆⠑⢒⣒⠛⠋⠉⣴⣿⣿⣿⠄⢀⣤⡰⣿⣿⣿
⣿⣿⡿⠝⣟⣛⠿⣂⡙⠛⠁⠀⠀⠙⠿⠛⠉⡰⣿⠿⠟⢾⣿⣿
⣏⠷⡸⠿⡹⢇⠾⢎⣿⣷⣦⣤⣴⣾⣶⣶⣾⡱⢆⠿⡹⠿⡰⢟",
    "⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⡿⢿⣿⣿
⣿⣿⢟⣵⢊⣭⣶⣮⣝⢿⣿⣿⣿⣿⣿⣿⡿⣛⣫⣵⡞⣼⣿⣿
⣿⡏⣾⣳⣿⣿⣿⢿⣿⣮⣫⣝⢿⣿⣿⡟⣼⣿⣿⡫⢾⣿⣿⣿
⣿⣇⠏⣿⣿⡟⡱⠁⢻⣿⣿⣿⠇⣿⣿⢱⣿⣿⣿⣿⣷⡝⣿⣿
⣿⣿⠊⣾⣯⢞⢻⣷⣄⠻⣿⣦⣭⣶⡹⡎⢿⡿⠘⢿⣯⣚⢿⣿
⣿⡏⣾⣿⣿⣤⡾⣻⣿⣷⣶⣭⣭⣝⣛⣪⣬⣥⡀⠘⣿⣿⡇⣿
⣿⣧⡺⠯⢞⢋⢸⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⡄⣙⣭⣾⣿
⣿⣿⣿⣿⢟⣫⡎⣿⣿⣿⡿⣻⣿⣿⣧⠻⣿⣿⣿⣇⢿⣿⣿⣿
⣿⣿⣿⣇⠿⠋⢰⣿⣿⢟⣵⣶⣶⣄⢀⡀⠈⠛⢿⣿⡎⢿⡿⣿
⣿⣿⣿⣿⣷⡆⠞⢛⡿⣒⣴⣿⣿⣿⣷⢝⠆⠀⣶⡝⠁⠈⠀⣸
⣿⣿⣿⣿⡟⠀⠀⠀⠀⣀⣴⣿⣿⡿⡁⠁⡀⢀⣾⣿⠀⠀⢠⣾
⣿⣿⣿⣏⠂⠀⣠⣶⣿⣿⣿⣿⣿⣇⣀⣤⣿⣿⣿⡟⠄⠀⣸⣿",
    "⣿⣿⣿⣿⢟⡛⡻⢿⣍⢻⣿⣿⣿⠿⣫⣭⣭⣛⢿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⡿⣷⣿⣿⣮⠑⣮⢻⣧⡪⣕⠈⣲⣮⣝⠻⠷⣮⡻⠿⣛⠿⣿⣿⣿⣿
⣿⡟⣱⡿⣣⠻⣋⣾⣿⢇⡿⠟⡐⢍⣿⣿⣿⣷⣦⡘⠋⠙⣟⠭⣬⣿⣿⣿
⣿⢟⣫⣾⣿⣿⣿⣿⠋⠈⣮⣽⣿⢿⣿⠿⠋⠈⣾⣷⣄⠐⢿⣿⣎⢿⣿⣿
⢣⣿⣿⠟⠉⡴⠋⠁⠀⠈⣮⣭⣥⡭⣒⠀⠀⢠⣿⣿⣿⣷⡈⣿⣿⣮⢻⣿
⡎⣿⡏⠀⠸⠁⠀⠀⠀⣈⣽⣿⡟⣼⠿⣓⡀⢸⣿⣿⣿⣿⣿⡌⢿⣿⡎⣿
⣇⢿⣇⠀⠀⠁⣀⣤⣴⣶⣶⣶⣶⣶⣿⣿⣿⣾⣿⣿⣿⣿⡿⠃⠘⣫⣾⣿
⣏⢮⡿⣦⠀⣸⣿⣿⣿⣿⣿⣿⣿⣿⣿⡿⣿⣿⣿⡎⠻⠟⠀⢀⣴⡝⣿⣿
⣿⣷⣾⣮⡅⣿⣿⣿⡿⠟⠉⠀⠉⠛⠛⠃⠻⣿⣿⣿⢠⡶⠂⠘⠻⣿⣎⢿
⣿⣿⢻⣿⢣⣿⣿⠟⢁⡀⡀⠀⠀⣰⣿⣿⣷⡹⣿⣿⡜⣧⣄⡀⠠⠶⢛⣼
⣿⡱⠳⣅⣿⡿⣣⣾⣿⣇⢷⡄⢰⣿⣿⣿⣿⣿⣜⢿⣧⠹⣿⣿⣿⣿⣿⣿
⣿⣷⡱⣹⣿⢱⣿⣿⣏⠝⢸⣿⡸⣿⣿⣿⣿⣟⡫⠑⢿⣧⠹⣿⣿⣿⣿⣿
⣿⣿⢱⣿⢇⣿⣿⣿⣿⣦⡄⢿⡇⣿⣿⣿⣿⣿⣿⣷⣦⠙⠋⠈⠻⣿⣿⣿
⣿⣿⠈⠉⠘⣿⣿⣿⣿⣿⣇⠀⠀⠸⣿⣿⣿⣿⣿⣿⣿⣇⠀⠀⢀⣿⣿⣿",
    "⣿⣿⡿⣿⣿⣿⣿⣿⣿⣿⠿⠿⠿⠿⢿⣿⣿⣿⣿⣿
⣿⣿⢱⣭⣝⣛⣋⣭⡥⠶⠾⢿⣿⡿⡶⡪⡙⢿⣿⣿
⣿⣿⣷⣭⣛⣛⣫⣭⣶⡶⠶⠦⠀⠪⠪⠊⠀⠈⣿⣿
⣿⣿⣿⡿⠿⣛⡫⠉⠀⣠⣶⣿⣿⣷⣦⣄⡀⢀⣿⣿
⣿⣿⢏⠞⠋⣭⡀⠀⠀⠻⠿⠿⣫⣭⣝⢮⠻⣷⣮⢽
⣿⣿⣌⠀⡠⣥⣶⣾⣿⣟⣥⣄⠋⠲⠟⣸⠆⠈⠁⡆
⣿⣿⡿⢂⣋⣭⣭⣭⣉⣘⠿⣾⢇⡆⠀⠀⠀⢼⣿⣾
⢟⠡⠆⢿⡯⠿⠿⠽⠿⣿⣿⣶⢮⡀⢴⣿⣿⣶⣬⢻
⡸⠆⡀⠀⣔⠂⠀⠀⠀⠐⠂⣰⣿⠃⠀⠉⠛⠁⡶⣸
⣿⣿⣿⣷⣮⣙⡲⠶⠶⢖⣛⣩⣵⣿⣿⣿⣿⣿⣶⣿",
    "⣿⣿⣿⣿⣿⡿⠿⢋⣝⠿⠿⣿⣿⡟⠁⠲⠊⢋⣉⣉⣭⣭⡛⢋⡩⢭⡻⣿
⣿⣿⣿⣿⣿⣷⣍⢸⣿⣿⡑⣿⣿⡷⠀⢀⣨⣭⣿⠟⣛⡛⢿⣏⠘⠷⢃⣿
⣿⣿⣿⡇⣮⣛⠇⠘⣿⢟⡝⠜⢭⣶⣶⠶⣬⣉⠉⠸⣯⡿⢸⣿⣇⠀⢻⣿
⣿⣿⣿⣿⡌⢣⣿⣿⣦⣿⢇⣾⡦⠩⠙⠚⠿⢿⣿⣦⣄⡒⠿⣻⡟⠀⢸⣿
⣿⣿⣿⣿⡟⡰⢱⡹⠿⠶⣛⣫⣵⡿⣢⡆⠘⠁⠈⠙⢟⣽⠃⠟⠁⢠⣾⣿
⣿⡿⡻⣿⠐⣇⠘⣿⢼⣿⣿⣿⣿⣯⣽⡃⢀⣀⢀⣤⣾⠋⢀⣀⡐⠻⣿⣿
⣿⡇⢳⣝⣁⡈⠓⠲⠿⢩⡻⠟⣛⣩⣥⣴⡶⢡⣧⠛⠁⠐⣿⣿⣿⣆⠘⣿
⣿⣷⠈⣼⣿⣿⣿⣿⣿⡄⠻⣮⢻⣿⣿⣿⣿⠿⡣⣀⣤⣾⣿⣿⣿⠏⢀⣿
⣿⣿⠇⠘⠿⣿⣿⣿⣿⣦⣤⣶⡿⠿⢟⣛⣫⣭⠸⣿⠿⠿⠛⠋⠉⠀⠘⢿
⡿⠁⢠⣾⠖⢶⣭⣭⡭⣵⣶⢲⣾⣿⣿⠿⠟⣹⣆⠀⠀⠀⣀⣤⠶⠄⠀⠈
⠁⢀⠸⣷⢿⣶⣨⡙⢿⡜⡇⠛⣩⣅⣶⣾⣦⣿⢟⣴⣾⣿⣿⣿⣿⢦⠀⠀
⠀⢿⣆⢙⠳⠭⢵⣾⣿⣷⣿⣿⣶⣭⣝⡫⠜⠱⣶⡎⢻⣿⣿⣿⣿⡇⠇⢠
⣧⡈⠻⢮⣵⡦⣒⡢⣬⣭⡭⡩⠤⣀⠲⠂⣠⡤⣨⢡⣤⠹⠿⠟⠋⠀⣠⣿
⣿⣿⣦⣤⣈⣙⠛⠛⠛⠛⠛⠉⠉⠡⢐⣊⣥⣶⣿⣷⣍⠀⠀⣠⣤⣾⣿⣿",
    "⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⡿⢿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣏⢔⢕⠿⠛⢛⡻⢿⣿⡿⢿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⡿⢡⣶⠿⢿⣿⠂⠱⠞⣣⡝⣿⣿⣿
⣿⣿⣿⣿⣿⣿⠇⢿⢱⣻⣷⢹⠆⠀⢈⣭⣶⣿⣿⣿
⣿⣿⣿⣿⢩⡶⢂⠈⠳⠭⠕⠋⠀⡰⡢⡊⣿⣿⣿⣿
⣿⣿⣿⣿⣷⣜⣫⡕⡐⡐⣶⣶⣿⣿⣶⣾⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣷⣮⣴⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿",
    "⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⠫⠕⠒⠭⢻⣿⣿⣿⣿⢟⡻⣿⣿⣿
⣿⣿⢫⣶⡙⢿⣿⣿⣿⠿⣓⣬⣭⣔⡻⢿⣿⠟⡁⠺⢟⣼⣿⣿
⡿⣛⢷⣍⠈⠢⡙⡿⣱⣿⢟⣭⣭⡻⣿⣷⠁⠚⠟⣴⡿⢟⣭⡻
⣘⠿⠃⠉⠃⡀⠀⢰⣿⣿⡸⣯⣿⢇⣿⣿⠀⠀⠀⠁⠚⢀⣩⣵
⣿⣿⡶⡤⢀⣀⣴⡎⡭⡝⠛⠶⣶⢫⢭⢻⢆⣶⣤⣶⡾⢿⣿⣿
⣿⡟⣌⠛⣠⠙⣿⣷⣭⣁⠀⠀⠀⠈⠍⡊⠾⠿⣿⣿⢜⢷⣈⢿
⣿⣷⣍⠀⠼⣃⣘⡻⢿⣿⡿⠂⢀⣀⠔⢵⣿⣿⣶⣄⢛⣴⣭⣾
⣿⣿⡿⣱⣿⣿⣿⣿⡷⡹⡿⢦⢍⣶⣤⣾⡿⣛⣛⢿⣧⢻⣿⣿
⣿⣿⡇⣿⣿⣿⣿⡟⠸⡸⡂⢗⡘⠿⠿⣿⢸⣯⣿⡇⡿⣸⣿⣿
⣿⣿⡗⣈⠀⣉⢻⡿⢖⣼⣿⣿⣷⡸⠽⠈⢳⣭⡭⢚⣥⡝⠻⣿
⣿⡟⣤⠁⣐⠏⣴⣾⣿⣿⣿⣿⣿⣿⣷⣦⣭⣭⠀⠀⢀⣄⠋⢈
⣿⣷⣤⣆⣉⣼⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣷⡜⠁⣹⣿⣿",
    "⣿⣿⣿⢟⡻⣿⡩⣝⢿⣿⣿⡟⠻⣿⡿⣿⣿⠙⣿⣿⣿⣿⣿⣿
⣿⠿⣿⣷⣍⠪⣳⠘⣎⢿⡟⠀⠀⠘⡇⡌⣿⢸⢜⣥⠄⢻⣿⣿
⣧⣝⣒⠪⢭⣃⣼⢷⣹⡷⣤⣄⠀⠆⠘⢸⡜⣴⣿⠟⣴⡧⠹⣿
⣿⣿⣿⠏⣴⠾⣿⠈⠋⡠⠿⢿⣧⠀⣬⢀⣴⣿⡏⣼⣿⢇⣆⢹
⣿⣿⣿⢸⡇⡏⡈⠣⠌⠚⠻⣷⠙⠀⢡⣿⣿⠏⣰⣿⢇⣼⠟⣸
⡱⢮⣝⣂⠁⢀⣥⣶⣤⡃⠤⠟⠀⢀⣿⣿⣿⣴⣿⠃⣼⡿⢀⣿
⣿⣷⣮⣝⡃⣨⣿⣿⡿⠛⣛⠖⢠⠈⣿⣿⣿⣟⣡⣾⠏⠀⣼⣿
⣿⣿⠿⣫⣾⣿⣿⠋⠶⢶⣤⣌⣛⡃⠘⠻⠟⠛⠋⠁⠀⠘⣻⣿
⣿⢱⣿⣿⣿⢟⠕⠁⢀⣴⣤⣬⣉⣛⠛⠷⠦⠀⠁⠀⠀⡩⠙⢿
⣿⣮⣋⣉⣒⣅⠠⣴⣿⣿⣿⣿⣿⠏⠀⠀⠀⢀⣤⣤⣄⣑⣀⣼
⣿⡿⠿⣋⣑⣒⣓⠬⣙⠻⠟⠋⠁⢀⠀⣀⠴⠭⣝⣛⠿⠿⢿⣿
⣿⣬⣍⣛⣋⣁⡲⠿⠟⣋⣴⣶⣿⣿⣷⣝⠻⠷⢖⣈⣓⣙⣓⣼",
    "⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⢟⣫⣝⡻⣿⣿⣿⣿
⣿⣿⣿⣿⠿⣛⡻⢿⣿⣿⣿⢁⠂⣹⡟⠍⠈⣿⣿⣿
⣿⣿⢏⢖⢿⣿⡿⠶⡌⠟⡛⠮⢫⡝⠻⠂⣠⣿⣿⣿
⣿⣿⢸⣀⣼⣿⡈⠀⠀⠘⢊⡴⠋⢠⣶⣾⣿⣿⣿⣿
⣿⣿⡧⣱⡎⠿⠛⠁⠀⠀⠈⠀⠀⠀⠹⣿⣿⣿⣿⣿
⣿⡿⣱⢫⣶⣶⠄⣿⣶⣔⢕⢕⠄⢀⣼⣿⣿⣿⣿⣿
⣿⠣⣱⣿⣿⣿⣷⣮⡉⠛⢛⠁⠐⠾⠋⠁⡈⠛⢿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⠀⠰⣿⣿⣶⣤⣎⢆⢇⣮⣂⣿
⣿⣿⣿⣿⣿⣿⣿⣿⠧⠀⠹⢿⣿⣿⣿⣷⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣯⡒⢕⣴⣦⣄⣹⣿⣿⣿⣿⣿⣿⣿",
    "⣿⣿⣿⣿⣿⣿⣿⣿⣿⡿⣫⣭⣭⠛⢹⠿⢿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⢟⣵⣶⣮⡋⣾⣿⣿⠇⠰⠃⡠⣚⣫⣭⣛⢿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⢸⣿⣿⣿⡇⠙⣡⣶⣷⣠⣶⣜⢿⣿⣿⣿⡇⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⠳⣍⠛⠛⠁⢠⢙⢿⣿⣿⢟⠛⠁⠻⠿⢛⣼⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣆⠘⠇⠠⡀⠀⠳⢖⣛⠳⠒⠀⠀⢀⣴⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⡟⣵⡶⢀⣴⣦⠀⠀⢸⡿⠀⢀⠀⠰⣿⣿⡟⠉⣩⣭⣿⣿⣿⣿⣿
⣿⣿⣿⢸⢘⣿⣿⡿⠿⠆⠀⢸⢁⣶⡕⠅⠀⣈⣤⠀⠈⠉⢉⣻⣿⣿⣿⣿
⣿⣿⣿⣎⢛⡻⣷⠤⠁⠀⢀⢤⡾⢟⠄⠀⣼⣿⣿⣦⣾⣿⡆⢹⣿⣿⣿⣿
⣿⣿⣿⢏⣾⠏⣠⣤⣶⡄⠀⠁⠀⠁⠁⠀⢻⡟⠻⢿⢿⣿⠄⢸⣿⣿⣿⣿
⣿⣿⡟⡼⢣⣾⢟⡛⠻⠟⠒⠀⠀⠀⢠⣾⣦⣙⠚⠒⠉⠁⣶⣝⢿⣿⣿⣿
⣿⣿⠑⣱⣿⣇⠟⣱⠁⡰⢀⣶⡿⠀⢸⣿⣿⣿⣿⣿⣿⡄⠀⣝⡳⣝⢿⣿
⣿⣿⣾⣿⣿⣿⣧⣣⣦⣤⣾⣿⢣⢀⣿⣿⣿⣿⣿⣿⣿⣿⡀⠸⣿⣮⡊⣿
⣿⣿⣿⣿⣿⣿⣿⢟⣛⠛⡛⠅⠁⢺⣿⣿⣿⣿⣿⣿⣿⣿⣷⣄⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣧⣭⡠⢊⣴⣾⣮⡢⠙⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿",
    "⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⡟⢭⣭⣝⢿⣿⣿⣿⣿⢟⣉⠉⠛⢿
⣿⣿⣿⣿⣿⡿⠸⣿⣿⡏⠈⠿⣿⣿⣧⡻⣿⢟⣵⣿⠿⠃⠀⠈
⣿⣿⣿⣿⡿⢣⡀⠹⠿⢿⣆⠀⠈⠙⠛⠿⣎⡾⠛⣁⠀⠀⠀⢠
⣿⣿⢟⣥⢾⣜⠁⣠⡿⣷⣮⡙⢷⣶⣶⡄⣿⡀⠘⢿⣿⣷⣶⣿
⣿⢏⣾⢗⠳⣿⣿⡿⡚⢾⣿⡷⠈⢿⣿⡿⣸⣿⣦⠈⠻⣿⣿⣿
⣿⢘⠿⣂⡰⡿⠿⣓⣀⡺⡛⠁⠀⠸⢟⣵⣿⣿⣿⡆⠀⠹⣿⣿
⣇⠿⠊⠛⠋⠀⠘⠻⠟⠴⠃⢀⣴⣤⣙⠿⣿⠿⠛⠁⠀⠀⢻⣿
⣿⣷⡖⣄⠀⡄⠀⢠⣦⣤⣴⣿⣿⣿⣿⣿⣶⣤⣀⠀⠀⠀⣸⣿
⣿⣿⣇⢿⣷⣤⣴⣿⣿⣿⣿⡿⢿⣿⣿⣿⣿⣿⣿⠆⠀⢠⣿⣿
⣿⣿⡟⡈⢿⣿⣿⣿⣿⡿⢹⣷⠀⠙⠻⠿⠿⠛⠁⢀⣴⣿⣿⣿
⣿⢟⣼⠇⠀⢉⡙⠛⠋⠁⠸⣿⠀⠀⠀⠀⣀⣤⣶⣿⣿⣿⣿⣿
⣿⣮⣀⣀⣤⣿⣿⣷⣶⣤⣤⣅⡀⠀⠀⢀⣼⣿⣿⣿⣿⣿⣿⣿",
    "⣿⣿⣿⣿⣿⣿⡿⣫⣵⣶⣭⣛⠿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⡿⣿⢸⣿⣿⣿⠿⣛⡻⢶⣭⣛⢿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⡿⢸⡮⢃⣛⠿⣿⣿⣿⣿⣷⣮⣛⣷⣮⡛⢿⣿⣿⣿⣿
⣿⣿⠏⡺⣷⣶⡿⢛⢿⣮⢻⣶⣮⣭⣭⡛⠛⠻⢿⣦⡙⢿⣿⣿
⣿⡏⣤⣔⣻⣿⣷⣤⣾⣿⣆⠻⠿⢛⣉⣠⣤⣶⣷⢹⣿⡄⠹⣿
⣿⣷⣝⠟⣛⠻⠿⣫⣿⣿⣿⣿⣮⣝⣛⠿⣿⠿⣣⣿⣿⣿⡀⢹
⣿⣿⣷⢱⣿⣮⣾⣿⣿⣿⣿⢿⣿⣿⣿⣷⣦⡈⠙⢿⣿⣿⣇⠈
⣿⣿⢇⡌⣿⣿⣿⣿⣿⣿⣿⣷⡹⣿⣿⢿⣿⡻⣆⠈⣿⣿⣿⠀
⡿⣫⣾⣿⠸⣿⣿⣿⣿⣿⣿⣿⣿⡜⣿⣇⢿⣿⡜⣰⣿⣿⡿⣸
⣇⢿⢫⣿⡆⠙⢿⣿⣿⣿⣿⣿⣿⣿⣜⣛⣜⣫⣵⣿⣿⡿⣱⣿
⣿⣷⣮⣭⣀⣠⣮⣛⢿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⡿⣫⣾⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣷⣮⣭⣛⣛⠿⠿⠿⣛⣫⣵⣾⣿⣿⣿⣿",
    "⣿⣿⢫⡝⣿⣿⣿⣿⣿⣿⣿⢟⣭⣛⡱⠎⣛⡻⣿⣿
⢫⣵⢿⣿⣮⡝⣿⣿⣿⣿⣿⣎⠻⡿⠿⠛⠉⣴⣿⣿
⣷⡉⡙⠛⠉⣈⣭⣭⡍⠉⠛⠃⡄⠙⠁⠀⠀⢻⣿⣿
⣿⣇⢿⢳⣽⢨⣝⠋⢰⣟⣷⠑⢹⣷⣶⡿⠀⣼⣿⣿
⣿⣿⡈⠮⠓⠛⠻⠿⣶⣭⣁⣴⡼⣿⣿⠁⠀⠘⣿⣿
⣿⣿⡇⠀⣄⠀⠀⠀⡇⠈⠉⢿⡃⣌⣡⣴⣷⡀⢻⣿
⣿⣿⢁⡀⢸⠀⢀⣤⡃⠀⣿⢹⠀⠻⢿⣿⠟⡁⣼⣿
⣿⣿⡧⢁⢸⠀⢾⡿⠁⣸⡿⠘⢠⣶⡀⠛⢰⠇⠘⣿
⣿⣿⠣⣿⢠⠀⠀⠀⣰⠟⠁⠀⣠⠈⠉⠓⠂⠀⠀⠹
⣿⣿⣷⣤⡘⠷⠶⠚⠁⠀⢀⣈⠁⢀⣀⣥⣒⣀⣠⣴",
    "⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⡿⣫⣵⣶⣶⣝⡻⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⡿⣛⣟⠧⠻⣿⡿⠋⠀⠙⡎⠻⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⡟⣾⣿⣿⡿⣿⣶⡀⠀⠀⠀⡸⢂⣙⢿⣿
⣿⣿⣿⣿⣿⡿⢟⣛⣯⣭⣭⣝⠓⠝⠋⠁⠀⠘⠉⡿⣦⣰⣧⢰⣿⣿⣷⢹
⣿⣿⡿⢫⣵⠾⢟⡿⣿⠿⠿⠛⢃⣤⡘⣜⢿⣶⡄⠀⠘⠿⣿⠎⠙⠿⠟⠁
⣿⢏⣶⣤⣴⡾⠗⠀⠐⠖⠿⡿⠘⠿⣿⣿⡇⠹⣇⢇⠀⠀⠀⠀⠀⠀⠀⣾
⣿⡘⣿⣿⡿⡷⠖⠀⠐⢿⣿⡿⠛⢦⠈⠻⠀⢠⡎⠸⡜⣦⡀⠀⠀⠀⡀⣿
⣿⣷⣬⠈⠀⠀⠀⠀⠀⠀⢹⡇⠀⠈⣧⣀⢸⡾⢿⡆⢳⣌⡉⠀⡀⠀⠇⣿
⣿⣿⣿⡇⡇⡄⠀⠀⠀⠀⠀⡇⠀⠀⠸⣿⣾⠁⠀⢡⡄⠝⠛⠋⠀⢿⣾⣿
⣿⣿⣿⣇⢁⣿⡄⠀⠀⠀⠀⢣⢀⣤⡄⢻⣿⣿⣴⢈⡀⢠⣄⠀⠀⢾⣿⣿
⣿⣿⣿⣿⣼⠟⠀⠀⢀⣤⡆⢸⠸⠋⠀⢸⣿⣿⣿⣿⡇⠈⠛⠷⠀⠘⣿⣿
⣿⣿⠟⡭⣢⠂⠀⠀⠈⠛⠋⢸⠀⠀⣆⣿⣿⣿⣯⣟⡻⢧⣀⣀⢄⢀⠈⣿
⡟⠱⣿⡦⠙⢦⣄⣀⣀⣀⣠⣿⣧⠼⠋⠁⠂⠀⠈⠙⠻⠷⣦⡤⡁⡁⡈⠻
⣷⣦⣤⣀⣀⣀⣀⣉⣩⣥⣀⣀⡀⠀⠀⠀⠀⠀⠀⣀⣀⣠⣤⣌⣈⣈⣠⣤",
    "⣿⣿⣿⣿⣿⡟⡻⣿⣿⣿⣿⣿⡿⢿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⡿⠷⠜⢮⡛⣛⣛⣛⠼⢗⣭⣛⠿⣿⣿⣿
⣿⡿⣫⣷⣾⡿⢟⣨⣭⣵⣶⣶⢟⣣⣤⣝⠻⣪⠝⣿
⣿⠱⡿⢋⣵⣾⣿⣿⣿⠟⣫⣶⣿⣿⣿⡏⡾⢐⢌⣿
⣿⣷⡀⢾⣿⣿⣿⠟⣡⣾⣿⣿⣿⣿⡟⣨⡴⣣⢸⣿
⣿⢏⠆⠈⠻⠿⠃⣼⣿⣿⣿⣿⣿⢏⣾⣷⣾⡟⣼⣿
⣿⢸⠀⠀⠰⣟⠆⠩⠛⠛⠿⠛⠱⣿⣿⡿⠟⡄⣿⣿
⣿⣷⢱⠀⠀⠀⠀⠀⠀⠺⠕⠀⠀⠀⠀⢀⡾⢸⣿⣿
⣿⣿⡏⣾⢟⣵⣦⠀⠀⠀⠀⢀⣀⣀⡠⢞⠁⢸⣿⣿
⣿⣿⣧⡻⠿⠿⢟⣔⣒⣒⣪⣵⣶⣶⣾⣿⣷⣾⣿⣿",
    "⡿⣟⠻⣿⣿⣿⣿⣿⣿⣿⡿⠿⢟⢫⢛⠿⢿⣿⣿⣿⣿⣿⣿⣿⢟⣫⡝⣿
⣷⡹⣿⣦⡙⠻⣿⣟⢭⣶⠾⠿⠃⣿⡄⠻⠷⠖⠈⠉⠛⢻⢟⣵⣿⠟⣰⣿
⣿⣿⡜⢿⠟⡀⠛⠉⢀⣤⣶⣾⢸⣿⣧⠀⠀⠠⣤⡀⠰⠿⣪⡟⠉⣰⣿⣿
⣿⣿⣿⠗⡘⣿⣦⡴⠞⠛⢿⣧⣿⡿⡿⢆⣠⣶⠿⠿⣴⣾⠋⡌⢿⣿⣿⣿
⣿⡿⢣⣿⣿⣿⡟⣼⣿⣠⣾⠿⠛⠻⢿⣿⣯⣵⣿⡀⢸⣿⣯⣿⡀⠹⣿⣿
⣿⢡⣿⣿⣿⣿⣿⣿⣿⢟⣵⠏⠀⠀⠀⠙⢭⣹⣿⣿⣾⣿⣿⡿⠃⠀⠹⣿
⣿⡸⠟⢩⠖⠂⠉⠉⠁⣾⠿⠒⢉⣍⠒⢄⢈⣌⣛⣋⠉⠁⠀⠈⠑⠤⣣⣿
⣿⣿⠇⠨⣒⠒⠉⠒⠊⠐⢶⣖⣤⠁⣤⣲⡭⠙⠋⠀⠉⠓⢢⠀⠀⢠⣿⣿
⣿⣿⡸⡀⠈⢦⣤⣄⠀⠀⠀⠈⠁⢀⣈⢥⠄⠀⠀⠀⣀⠤⠃⡠⣠⣿⣿⣿
⣿⣿⣷⣝⢦⡀⠀⠈⢣⡀⠀⠀⠉⠙⠋⠁⠀⠀⡠⠊⠀⢠⠎⣾⣿⣿⣿⣿
⣿⣿⣿⣿⢸⣷⣤⣴⣷⡊⠙⠲⠤⠤⠤⠖⢒⣭⡴⡲⢤⣾⡈⢿⣿⣿⣿⣿
⣿⣿⡟⣵⣿⢊⣭⣥⡲⠊⡢⣀⠀⠀⢀⡴⣋⠀⣰⣿⣷⣝⢿⡶⢹⣿⣿⣿
⣿⣿⣷⣭⣵⣿⣿⣿⣿⣿⣿⡔⣮⡭⢉⣾⣿⣿⣿⣿⣿⣿⣷⣶⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣶⣶⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿",
    "⣿⣿⣿⣿⣿⣿⣿⣿⣿⡿⣿⢿⣽⣟⣟⣿⣿⡿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣟⣿⣽⣾⣛⢿⣽⣟⠯⠻⣳⣯⣺⣽⣟⡿⣾⣿⢿⣿⣿⣿⣿⣿
⣿⣿⣯⣿⣻⠻⢌⢅⡣⡵⠁⠲⠍⢨⠲⠰⢝⡢⣙⠾⣫⣛⣿⣾⢿⣿⣿⣿
⣿⣿⣚⢽⣗⠎⣚⠌⠠⠚⠀⠀⠐⠀⠁⠀⠁⠀⠲⠌⡳⢹⣸⢽⣿⢷⣿⣿
⣿⡺⠹⢢⠓⡕⠂⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠅⠚⣘⢵⣫⣟⣿⢾⣿
⣯⣎⠆⠐⠁⠀⠀⠀⠀⠀⠀⠀⠀⠀⢀⣠⣶⠀⠀⠈⠂⢡⠊⣜⢽⣞⣿⣿
⣯⣧⠄⠀⠀⠀⠀⠀⠀⠀⠀⠀⢀⣴⣿⣿⡟⠀⠀⠀⠀⠉⠠⡚⣁⣽⣽⣽
⣿⢾⠁⠀⣦⣤⣀⡀⠀⠀⠀⠰⡟⣿⡿⠏⠀⠀⠀⠀⠀⠀⠰⠌⣝⢾⣽⣿
⣷⣻⡤⠀⠈⠻⢿⣿⡴⠀⠀⠀⠀⠁⠀⠀⣤⡀⠀⠀⠄⠔⠠⢸⢜⣾⣷⣿
⣷⣟⡾⡠⠂⠀⠄⠀⠀⢤⣄⠀⠀⠀⠀⠀⠈⠳⠀⠀⢒⢳⡨⣎⢯⣷⣿⣿
⣿⡾⣟⣵⣢⡃⠠⠀⠄⠀⠙⠆⠀⠀⠀⠆⠑⡀⠂⡀⣙⣼⡽⣯⣿⣷⣿⣿
⣿⣿⣗⡯⣲⢿⡽⣤⠘⡠⠁⣀⣢⠀⠈⢎⢃⢘⠡⢳⣦⢷⣟⡾⣷⣿⣿⣿
⣿⣿⣿⣿⣽⣽⣯⢯⡟⡯⡧⢦⣗⣾⢽⢽⠧⣼⣻⣗⣽⣯⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣿⣾⣶⣯⣾⣧⣿⣯⣿⣿⣷⣿⣿⣿⣿⣿⣿⣿⣿⣿",
    "⣿⣿⣿⣿⣿⣿⣻⣿⣿⣿⣿⣿⣿⣿⣿⡿⠋⠉⣿⣿⣿⣿⣿⣿
⣷⠈⠙⠻⢿⣯⣿⣿⣿⠾⠿⠷⠷⠿⠋⠀⠀⠀⣿⣽⣟⣿⣿⣿
⣿⡇⠀⠀⢀⠜⠉⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⢸⣿⡷⠷⠟⠛⣿
⣷⣿⡀⠀⠂⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⢠⣾⣿
⣧⠉⠁⠀⠀⠀⠀⠀⠀⠀⠀⢠⣶⣾⡿⢀⡆⠀⠀⠀⣴⣟⣿⣿
⣿⣧⠀⠈⢷⣦⠄⡀⠀⠀⡔⢍⡿⠟⠁⣾⠁⠀⠀⠈⠙⠻⣿⣿
⣯⡉⠀⠐⢄⠙⠊⠈⠀⠀⠀⢀⡀⢸⡌⠇⠀⠀⡐⠈⠑⣾⣿⣿
⣿⠟⠒⠀⢀⠙⢦⡸⣦⣸⡗⣼⠙⢾⠁⠀⠀⠰⠀⠀⠐⠁⠈⢻
⣇⠀⡠⠤⠤⢔⠀⠁⠘⠈⠃⠈⠀⢀⠠⠂⢉⠃⢀⠎⠀⠀⠀⢾
⡿⠋⠀⢠⠞⠁⡠⠊⢢⣄⡀⠀⡔⠁⠀⢠⠾⠴⠋⣠⠔⠁⠀⣸
⣷⣄⡔⠁⠀⠈⠀⢀⣿⣿⣯⣧⣧⣀⣀⠖⢤⣄⡀⠑⣤⣲⣿⣿
⣿⣿⣷⣤⣴⣄⣠⣾⣿⣿⣿⣿⣿⣿⣶⣤⣀⣻⣾⣿⣿⣿⣿⣿",
    "⣿⣿⣿⣿⣿⡍⠻⣿⡟⢿⡿⠛⠙⣿⠿⢛⣿⣿⣿⣿⡿⣿⣿⣿
⣿⣿⣿⣿⣿⣷⡀⠈⠀⠀⠀⠀⠀⠀⠀⠉⠙⠛⠋⠁⣠⣾⣿⣿
⣿⣿⣿⣿⣿⠏⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠠⠚⣻⣿⣿⣿
⣿⣿⣿⣿⡏⢠⡀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠈⠙⣻⣿⣿
⣿⣿⣿⢿⠁⠘⣏⡆⠀⠀⢀⣠⣤⡆⠀⠀⠀⠀⠀⠀⠚⢛⣿⣿
⡿⠋⠀⢸⠀⠀⡀⠀⠀⠀⠃⠛⠋⠁⣀⡄⠀⠀⠀⠀⠐⣿⣿⣿
⡁⠀⠀⢸⠀⠀⠈⢦⢢⡲⣔⢿⡜⣿⠜⠀⠀⠀⠀⠀⠀⠙⠁⣹
⣿⣶⣾⣿⡀⠀⠀⠀⠀⠉⠚⠚⢉⡠⠄⠀⠀⠀⠀⠰⠀⠀⣰⣿
⣿⣿⣿⣿⠗⡄⠀⠀⠀⠀⠀⡔⠁⠀⠀⠀⠀⠀⢀⠆⢀⣴⣿⣿
⣿⣿⣿⠟⠀⠈⠢⢀⡀⠀⢸⠀⠀⠀⠀⣀⠤⠒⠁⠀⠘⣿⣿⣿
⣿⣿⣷⣦⣄⣀⣀⣠⣬⣶⣤⣼⣼⣤⣯⣄⡀⠀⠀⠀⠀⢻⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣦⣄⠀⣀⣀⣿⣿",
    "⣿⣿⣿⣿⣿⣿⡟⣭⢻⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣧⢻⡎⡿⠿⠿⣿⣿⣿⣿⡿⢿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⢟⡜⣇⢎⣿⣮⣳⣾⣝⠁⠀⠀⠈⣙⡻⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⡟⣿⣷⢙⣾⣿⠿⡱⣣⣿⣧⠀⠀⣸⣿⣿⣮⢻⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣧⢙⢿⢹⡻⡵⣛⡍⣮⣛⡋⢠⣄⡻⣿⣿⣿⠀⢉⣝⢿⣿⣿
⣿⣿⡿⠁⢄⣿⡮⣒⣼⡄⢚⣺⣵⣿⢟⠁⣿⡻⣿⣮⡛⠋⢠⣾⣿⡎⣿⣿
⣿⣿⠀⣋⢀⣿⣧⣿⣟⣴⣿⡿⠋⡔⣼⣷⣮⣛⣛⢉⣴⣶⣦⢹⣿⢇⣿⣿
⣿⠃⠺⣿⢇⣿⣿⣾⣭⣉⡩⢤⣪⣾⣿⣿⣿⣿⣿⣮⡻⡷⠟⠁⠉⢼⣿⣿
⣿⡷⢀⣴⣮⡻⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⢟⣕⣶⡆⣤⣤⡀⠈⣿⣿
⣿⡇⠈⠿⠟⠣⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⡸⡻⣿⢸⣿⡿⢟⣼⣿⣿
⣿⣿⡶⣀⢀⣀⣈⢻⣿⣿⣿⣿⣿⣿⣿⡿⣫⣶⣶⣮⢉⡈⢡⣶⣿⣿⣿⣿
⣿⣿⣇⠻⡎⠛⢋⣶⣶⣮⡻⢟⣵⣦⡶⠁⠛⠊⠉⠀⣾⡿⣸⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣶⣶⡸⣷⠝⠛⠀⣴⣭⣭⣀⠀⠀⣦⣀⣀⣫⣾⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣦⣄⣀⣤⣈⠻⠿⠿⢗⣴⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿",
    "⣿⣿⣿⣿⣿⣿⡟⣵⣎⠿⠿⠿⠿⠿⡿⣛⠭⠦⢹⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⡟⢜⣭⣶⣾⣿⣿⣷⣦⣾⠁⠀⠀⣼⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⠃⣾⣿⣿⣿⣿⣿⣿⣿⣿⣿⣧⠀⠘⣿⣿⣿⣿⣿
⣿⠿⢟⣛⢿⠐⣂⣪⣿⣿⣏⠑⢐⣒⣪⣿⣿⢣⣤⠘⣭⠻⢿⣿
⢣⡛⠊⠙⢀⡀⣯⣶⣶⣾⣭⡻⠿⠟⣣⡿⣿⣧⠀⠀⠀⠈⠃⢿
⡱⠂⠀⠀⠈⠁⠩⣶⣶⣯⠏⠀⠀⢉⣥⣾⡱⠶⠾⣷⡄⠀⠘⣣
⣿⣷⣦⠀⠀⠀⠀⠉⠉⠁⢀⣴⣾⣿⣿⣿⣿⡹⣆⠀⠀⠀⢈⣿
⣿⣿⣿⣷⣤⣀⠀⠀⠀⠀⠾⠋⠉⠉⠻⠿⠋⠀⠀⠀⠀⠀⣿⣿
⣿⣿⣿⣿⣿⠟⢀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠒⠂⠄⢹⣿
⣿⣿⣿⣿⡏⠀⠘⡄⠀⠀⠀⠀⠀⠀⠀⠀⠀⡌⠐⠗⠀⠀⠘⣿
⣿⣿⣿⣿⣿⠄⠀⠈⠢⢄⡀⠀⠀⠀⠀⠀⠀⠁⠀⠀⠀⠀⠀⣿
⣿⣿⣿⣿⠱⠰⠶⠀⠀⠀⢨⣭⣤⣄⣀⣀⣀⡀⠠⠶⠱⠶⠦⢸",
    "⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⠏⣍⢿⣿⣿⣿⣿⣿⣿⣿⡿⠿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣿⡏⣸⡿⢊⣛⣛⣛⠻⠟⣋⠥⢲⢠⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⢟⡛⣴⣿⣿⣿⣿⣿⣿⣿⣭⡀⡴⣱⣶⣬⣭⣛⢿⣿⣿
⣿⣿⣿⣿⣿⣟⢕⣿⢇⡗⡙⢿⣿⣿⣿⣿⣿⣿⡿⣁⢿⣧⢹⠏⡟⣧⢻⣿
⣿⣿⡿⠟⣋⢍⣾⣿⢸⣿⢂⣾⣿⡟⠍⠩⠭⢻⡇⠉⠈⠀⠁⠀⠀⢴⣿⣿
⣿⢋⣶⣿⣿⠎⢏⣾⣧⠇⣾⣿⣿⡇⠐⢮⣽⠟⢀⣾⡇⠀⢠⡀⣀⡌⢿⣿
⣿⢸⣿⣶⣦⢀⡜⣿⢟⣧⢻⠿⢋⣀⣀⣠⣤⣞⠟⣵⠆⢶⠜⣿⣿⣿⠌⣿
⣿⡇⣿⣿⣿⡇⢿⡌⡺⢿⣷⣶⡟⣿⣿⣿⢿⣿⣇⠿⠬⠜⠀⣛⣉⣡⣼⣿
⣿⣷⢹⣿⣿⣧⠘⣿⠮⢳⣦⣍⠈⠙⠛⠉⠘⠋⠉⢡⣤⣤⣾⣿⣿⣿⣿⣿
⣿⡿⢸⣿⣿⡿⢧⡀⢾⣆⣿⣿⣿⣶⣄⣀⣀⣠⡄⡈⠻⣿⣿⣿⣿⣿⣿⣿
⣿⣇⢿⡹⣜⢧⡰⣤⣤⣿⡿⠟⠉⠉⠛⢿⣿⣿⣷⣿⣷⣌⠻⣿⣿⣿⣿⣿
⣿⣿⡱⣾⣶⣷⠖⠛⠉⣡⣤⣶⣿⣿⣶⣌⡙⠻⣿⣿⣿⣿⠆⠹⣿⣿⣿⣿
⢟⡭⢴⣮⣭⣁⣀⣤⠄⢹⣿⣿⣿⣿⣿⣿⣷⡀⠀⠙⣋⣥⣤⣒⠊⣿⣿⣿
⣮⣜⡋⠒⠛⣋⣩⣤⣶⣿⣿⣿⣿⣿⣿⣿⣿⣿⣦⣙⠛⠓⠒⣉⣡⣿⣿⣿",
    "⣿⣿⢟⢩⣝⠿⠛⠉⠰⠈⠁⠆⠉⠛⠿⣫⡍⡻⣿⣿
⣿⡯⡰⣮⡙⠀⣴⢶⡄⠁⠀⢨⡶⣦⠈⢋⡴⢂⢹⣿
⢟⣃⢃⡮⠐⢋⡌⠉⠑⠢⠔⠊⠉⢡⡙⠊⢴⡘⣘⡻
⢢⠀⢚⠇⢠⡼⣓⠿⢷⣦⣴⡾⠿⣚⢧⡄⠸⣓⢠⠐
⡧⣃⡀⢑⣥⣜⡻⠿⠷⣙⣋⠾⠿⢟⣣⣬⡈⢀⣃⢼
⣷⠁⡆⠀⠀⠀⢙⢿⣿⣿⣿⣿⡿⡋⠀⠀⠀⠀⠈⣾
⡇⢰⠀⠀⠀⠠⣿⡇⣿⣿⣿⣿⢸⣿⠀⠀⠀⠀⠀⢸
⣷⠈⠀⠀⠀⣿⣘⣵⣿⣿⣿⣿⣮⣃⣿⠀⠀⠀⠀⣾
⣿⣧⡺⣾⣆⠹⣿⣿⣿⣿⣿⣿⣿⣿⠏⣰⣧⢀⣼⣿
⣿⣿⣿⣮⣝⣓⣀⣽⣿⣿⣿⣿⣯⣐⣚⣻⣵⣿⣿⣿",
    "⣿⣿⣿⣿⣿⣿⢟⣫⣷⣾⣝⢿⣿⣿⣿⣿⡿⣫⣶⣮⣝⡻⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⢟⣵⣿⣿⣿⣿⣿⣏⣿⣿⣿⣿⢱⣿⣿⣿⣿⣿⣮⡻⣿⣿⣿⣿
⣿⣿⣿⢏⣾⣿⢟⠭⠙⢿⣿⠟⣼⣿⣿⣧⠻⣿⡿⠫⠭⡻⣿⣷⡹⣿⣿⣿
⣿⣿⡟⣼⡿⡱⠁⠀⠀⠀⢃⢇⡿⣿⣿⢿⡸⡘⠀⠀⠀⠈⢎⢿⣧⢻⣿⣿
⣿⣿⢱⡿⡱⠁⠀⠀⠀⠀⢸⢸⢷⢿⡿⡾⡇⡇⠀⠀⠀⠀⠈⢎⢿⡎⣿⣿
⣿⢫⣾⢣⠃⠀⠀⢀⣄⢀⢇⢧⢸⢘⡃⡇⡼⡸⡀⣠⡀⠀⠀⠘⡜⣷⡝⣿
⢣⣿⢟⣘⠀⢀⣴⣿⣿⣎⢾⣚⢿⣫⣝⡿⣓⡷⣱⣿⣿⣦⡀⠀⣃⡻⣿⡜
⡸⣷⣿⡿⣱⣿⣿⣿⣿⣿⡎⣟⣧⢻⡟⣼⣻⢱⣿⣿⣿⣿⣿⣎⢿⣿⣾⢇
⢃⢿⣿⢱⣿⣿⣿⣿⣿⡿⡸⡿⡛⣿⣿⢛⢿⢇⢿⣿⣿⣿⣿⣿⡎⣿⡿⡈
⣜⣂⢿⡸⣿⣿⣿⣿⠿⣱⣿⣾⣧⣝⣫⣼⣷⣿⣎⠿⣿⣿⣿⣿⢇⡿⣑⣵
⣿⣿⡎⡣⣛⠫⢭⢲⣭⣛⡿⣿⣿⣿⣿⣿⣿⢿⣛⣭⡖⡭⠝⣛⢜⢳⣿⣿
⣟⠭⣘⠱⡟⣜⡳⠮⣛⠿⠿⢗⣭⣭⣭⣭⡺⠿⠿⣛⠵⢞⣣⢻⠎⣃⠭⣻
⣧⣭⣶⣭⣼⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣧⣭⣶⣭⣼
⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿",
    "⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⢟⣫⡕⣲⣖⠒⠉⠛⢿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⡿⣡⡖⡍⠀⠋⠕⣾⡷⠀⠀⠙⣿⣿⣿⣿
⣿⣿⣿⣿⠁⠁⣁⣠⣤⣤⣤⣀⣀⠀⠀⠀⢸⣿⣿⣿
⣿⣿⣿⣿⢰⣶⣿⣿⣿⣿⣿⣿⣿⣿⣷⣄⢸⣿⣿⣿
⣿⣿⣿⣿⣧⢻⣿⣿⣿⣿⣿⣿⣿⣿⣿⢣⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣷⣝⡻⢏⠶⠶⢎⠿⣛⣵⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣷⣶⣶⣶⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿",
    "⣿⣿⣿⣿⣿⣿⠿⢟⣛⣛⣛⣛⠿⢿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⡿⣫⣶⣿⣿⣿⣿⣿⣿⣿⣷⣮⣝⢿⣿⣿⣿
⣿⣿⢏⣾⣟⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣷⡹⣿⣿
⣿⡏⣾⣿⣿⣎⢿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣷⢹⣿
⣿⢱⡹⣿⣿⢿⣮⣻⣞⣿⡿⣛⣭⣭⣭⣿⣿⣿⡇⣿
⣿⡜⣿⣮⣟⡾⣿⣿⣿⣷⣏⣿⣿⣿⣿⣿⣿⣿⢇⣿
⣿⣧⢻⣿⣿⡹⠷⢶⣯⣭⣽⣛⣛⣛⣻⡍⠁⠠⣸⣿
⣿⣿⣧⡻⣿⣿⣦⡀⣠⣬⣭⣭⢍⣾⠟⢀⢔⣵⣿⣿
⣿⣿⣿⣿⣮⣝⡻⠿⣮⣝⣛⣵⠿⣅⣲⣵⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣶⣶⣶⣾⣿⣿⣿⣿⣿⣿⣿⣿",
    "⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⡿⠿⢿⣿⣿⣿⣿⣿⣿⣿⡿⠿⣿⣿⣿⣿
⣿⣿⢟⡫⠉⠙⠻⣿⡿⣛⠭⣶⣾⣿⣷⣶⠭⣛⢿⠟⣭⣶⣿⣿⣶⠝⣿⣿
⣿⢣⢫⣘⣣⡆⣤⣦⢎⣛⣋⣂⣽⣿⣯⣐⣙⣛⢁⠇⣻⣿⣿⡟⣁⡻⠜⣿
⣿⡰⣷⣸⣿⡿⠸⡿⣸⣿⣿⡿⣛⣛⣛⢿⣿⡏⡞⢿⣟⣬⢛⠼⢿⣿⡇⣿
⣿⣷⣝⡻⠏⠾⣓⣡⣵⡢⡰⣭⡻⣿⣿⣿⣿⣧⢻⣦⣿⡾⣩⣿⣿⡟⣼⣿
⣿⣿⣿⡿⣸⣿⢣⣿⣿⠛⢷⣍⢓⢹⣿⣿⣿⣿⣷⣝⡻⠧⠻⢟⣫⣾⣿⣿
⣿⣿⣿⡇⣿⣿⡜⣿⣿⣷⣶⣿⡟⣼⣿⣿⣿⣿⣿⠿⣛⣂⡂⢸⣿⣿⣿⣿
⣿⣿⢟⣥⣶⣶⣭⡪⣝⣛⣛⣭⣾⣿⣿⣿⡿⣫⣶⣿⣿⣿⣷⣳⣝⢿⣿⣿
⣿⢣⣿⣿⣿⣿⣿⣿⣮⢻⣿⣿⣿⣿⣿⢏⣾⢹⣿⣿⣿⣿⣿⣧⠛⣈⢿⣿
⡏⣾⣿⣿⣿⡿⢛⣿⢻⣧⢛⢕⢕⢝⠍⣾⡿⣧⠻⣿⣿⢟⣿⡟⣼⣿⡜⣿
⡇⣮⡛⣿⡍⠾⣻⣿⡎⢟⠀⠑⠁⠑⢸⣿⣷⣝⣲⣾⣯⣛⢛⣥⢭⣽⢇⣿
⣿⡔⡾⠿⢿⣿⣿⣿⢇⡟⡀⠀⠀⠀⠈⣿⣿⡟⠿⣿⣿⡾⣭⢡⣾⡟⣼⣿
⣿⣿⣮⣝⡳⠾⠿⣋⣬⣾⣿⣷⣶⣶⣿⣜⢿⣿⣷⣶⣶⣾⣿⣽⢟⣼⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣷⣮⣝⣛⣛⣛⣭⣶⣿⣿⣿⣿",
    "⣿⣿⣿⣿⣯⣀⠀⢀⡀⠉⠛⠿⠟⠻⠛⠿⡿⠟⠛⠛⠛⠛⠛⠛⠻⢿⣿⣿
⡩⠤⠤⣀⣀⣀⣀⣀⠈⠑⢤⡀⡀⠀⠀⠀⠀⠀⠀⠀⣀⣀⠀⠀⠀⠀⠀⠙
⣿⡿⠓⠀⠀⠀⠈⠉⠉⠀⠀⠉⠳⠀⠀⠀⠀⠠⢀⣒⠊⠭⠥⠀⠀⠈⢻⣿
⣿⡴⣰⣾⣿⣷⡄⢀⢀⠔⣋⣉⣀⣀⠀⠀⠀⠀⠐⠒⠒⢒⠤⣀⠀⠀⣀⡙
⣿⢱⢸⣿⢱⣲⠁⡟⣠⣾⡿⣿⣿⡿⣿⣷⣌⠳⠦⠀⣄⠈⣿⣦⡩⡢⠘⣿
⣏⠶⣾⣿⣷⣶⡇⣼⣛⣭⡕⣿⣿⡗⣭⣭⣛⣦⢰⣶⣮⢄⣉⢹⡏⢸⣄⣿
⣿⣧⡐⠍⣹⣿⡇⣿⣷⠥⢕⣿⣿⣷⣥⣭⣾⣿⢸⣿⣿⣜⣚⣼⡷⠗⢹⣿
⣿⣿⣿⣮⣝⡻⠧⢻⣿⣎⢭⠛⠛⢫⠅⣝⣿⡟⢸⣿⣿⣿⣯⠑⠂⠀⣿⣿
⣿⣿⣿⣿⣿⣿⠟⠈⢿⣿⣤⣤⣤⣤⣼⣿⡿⠁⠙⠿⣿⣿⣿⣿⡷⣰⣿⣿
⣿⣿⣿⣿⡟⢁⡀⠀⠈⠙⠻⠿⠿⠿⠛⠋⣠⠂⠀⣠⣄⠉⢉⣭⡰⣿⣿⣿
⣿⣿⣿⠋⠀⠀⠈⠑⢄⢩⣓⣒⣒⣒⣒⣛⣡⠀⠀⢉⡡⠤⢬⣉⠁⢿⣿⣿
⣿⡟⠁⡀⠉⣑⠢⢄⠀⢊⣝⣛⠿⠿⠿⢟⣛⢀⡔⣵⣾⣿⣷⣮⡳⡄⣿⣿
⡏⠾⠿⠰⢪⣶⡕⢀⣴⣿⣿⣿⣿⣿⣿⣿⣿⣷⣕⣙⠿⠿⠿⠟⣑⣵⣿⣿
⣿⣿⣿⣿⣶⣶⣾⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿",
    "⣿⣿⢟⡻⣿⣿⡿⠿⠿⢿⣿⣿⠿⢿⢟⡻⣿⣿⣿⣿
⣿⣿⣜⠃⣬⣴⣾⣿⣿⣷⣮⣱⡟⠡⠿⠃⣿⣿⣿⣿
⣿⡟⡍⣾⣿⣿⣿⡿⠗⠙⠛⠻⣴⠎⢷⡄⠁⠈⣿⣿
⡟⣼⠁⢿⣿⣿⡏⠀⡠⠂⣠⢰⠁⢠⣾⣿⠀⣼⣿⣿
⣇⠃⢀⡜⣿⣿⣷⡰⣔⣀⣫⢎⠀⢸⣯⠁⠀⣿⣿⣿
⣿⣿⣿⢱⣿⣿⣿⣿⣶⣶⣶⠇⠀⣿⡟⠀⠀⢻⣿⣿
⣿⣿⣿⡜⣿⣿⣧⢈⣿⡿⡋⠀⣼⠿⠁⣄⠀⠈⣿⣿
⣿⣿⣿⣿⣮⣛⣛⠛⠫⣂⣴⡞⠀⣠⣾⣿⣷⣾⣿⣿
⣿⣿⣿⣿⢫⣶⣶⣿⣿⣿⢋⣼⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣷⣭⣝⡻⠿⢋⣼⣿⣿⣿⣿⣿⣿⣿⣿⣿",
    "⡿⠿⢿⣿⣿⡿⣛⠻⣛⡛⠛⠩⠴⢎⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⡸⡿⣷⣶⣶⠰⠃⣠⣭⣷⣤⡀⠀⠈⢛⣫⡍⢻⡿⣛⡻⠿⣿⣿
⣷⡸⣿⡟⡕⣠⣾⣿⣿⣿⣿⣟⣤⣾⣿⡟⢠⡏⣾⣿⣿⣿⣮⢻
⣿⣿⣶⡞⢰⣿⣿⣿⣿⣿⣿⣿⠿⣿⠏⠀⠈⠿⢨⡻⢿⣿⡿⣸
⣿⣿⣿⡇⣿⣿⣿⣿⣿⠟⢋⠀⡶⣸⣿⠀⣴⣿⣷⣭⣥⣵⢸⣿
⣿⣿⣿⡇⢿⣿⣿⠟⢡⣚⣒⣒⣵⣿⠃⢸⣿⣿⡿⠛⢩⣵⣿⣿
⣿⣿⣿⣿⠸⣿⠋⣠⣿⣿⣿⣿⢟⣥⣀⠀⠙⣯⠀⠴⠿⠿⣛⢹
⣿⣿⣿⣿⣄⠛⠀⠀⠿⣛⣭⣶⠿⠿⣛⡅⠀⠘⣷⡹⣿⡿⠏⢸
⣿⣿⣿⣿⣿⣷⡶⣠⢙⡲⠶⠶⢟⣛⣭⡶⠄⠀⢹⣷⠀⠀⣠⣿
⣿⣿⣿⣿⣿⣿⢱⣿⠈⠙⢛⣛⣛⣭⣵⡾⠃⠀⠀⠋⠀⠈⠻⣿
⣿⣿⣿⣿⣿⣿⣎⠋⠀⠀⠀⠉⣭⣭⣥⣶⣆⡀⠀⠀⠀⠀⠀⠈
⣿⣿⣿⣿⣿⣿⣿⣷⣶⣧⣀⣼⣿⣿⣿⣿⣿⣿⣷⣄⠀⠀⢀⣴",
    "⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⡟⣷⣮⣛⠿⢫⣶⣮⢻
⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⡿⣟⣯⣭⣬⣛⠿⣿⣾⣿⡇⢿
⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⡿⣫⣾⣿⡿⢋⠙⣿⣷⡜⣿⢟⣻⡸
⣿⣿⢭⣶⣾⢍⣫⣭⣭⣟⣛⣛⣻⠿⣹⠿⣿⣏⠼⣙⣽⣿⣿⣧⠁⠻⠿⡃
⣿⣿⣷⣯⣫⣿⣿⣿⣿⣿⡿⠿⢿⣿⣶⣄⢂⣿⣿⣿⣿⣿⣿⣭⣓⠶⢚⣼
⢟⣯⣷⣶⣿⣿⣿⣿⣿⣱⣾⣿⣷⣎⣿⣿⣧⢛⡛⣛⠿⢿⣿⣿⣿⣿⡸⣿
⣮⣟⡿⢿⣿⣿⣿⣿⣇⢿⣿⣿⣿⡿⣸⣿⣿⢸⣿⡜⣷⢳⡌⡕⢶⣽⣧⢿
⣿⣿⡿⣇⢿⣿⣿⣿⣿⣮⣝⣛⣯⣽⣿⣿⠣⠿⣛⠵⠟⡸⠱⠃⢇⣿⡟⣼
⣿⣕⣻⠿⠯⡻⢿⣿⣿⡿⠿⢟⣛⡛⣭⣵⣿⣿⣶⣕⠶⣦⣄⣠⣾⢟⣼⣿
⣿⣿⣿⣿⣿⣿⣿⣶⣶⣟⣥⡲⢍⣘⣻⢿⣿⣿⣿⣿⣿⣶⡹⠿⠗⢸⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⡿⣼⡿⣹⣿⢫⣭⣾⣿⣿⣿⣿⣿⣿⣧⢛⣢⢆⡹⢿
⣿⣿⣿⣿⣿⣿⣿⣿⣧⣛⣴⡹⢿⣮⢻⣿⣿⣿⣿⣿⣿⣿⣿⣷⣐⠫⣦⡇
⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣷⣶⣿⣿⣿⣿⣿⣿⣿⣿⣿⡧⡻⣿⢿⢣
⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣷⣅⢟⣬⣼",
    "⣿⣿⣿⣿⣿⣿⣿⢿⠋⡌⢟⣭⣶⠈⡿⠿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⢫⣭⣛⡃⢇⣼⢠⣿⣿⠏⣠⣾⠇⠸⢿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣧⢻⣿⡇⠘⣿⣿⣿⣏⣴⣿⢃⣴⣿⠃⣿⣿⣿⣿⣿⣿
⣿⣿⠿⣛⣃⠛⠁⢰⠝⣿⣿⡿⢫⣶⢹⡿⠁⢀⣤⣍⡛⠿⣿⣿
⡿⢱⣿⣿⣿⣿⡄⠐⣶⣿⣿⣄⣁⣥⠟⠀⠀⠻⠿⠿⠿⠷⠶⢹
⣇⠘⣿⣿⣿⣿⡿⠀⠑⠭⠭⠟⠋⠁⣀⣠⡀⠀⠀⡀⠙⢿⣿⣿
⣿⣦⡈⠙⠛⠋⠁⠀⠀⠀⠀⣤⣶⣶⡌⠋⠀⠠⠚⠁⠀⠈⠛⢿
⣿⣿⡿⠗⢂⣀⣀⣀⠀⠉⠑⠆⠹⠋⠀⠀⣠⢠⣶⣦⢻⣶⣤⠀
⣿⡟⢀⣾⣿⣿⣿⣿⣿⣦⠀⠀⢀⣴⣀⣚⣛⣜⡉⠉⠀⣝⣡⣾
⣿⡇⢸⣿⣿⣿⣿⣿⣿⠟⠀⢴⣿⣿⣿⣿⣿⣿⣧⡻⢤⣝⠿⣿
⣿⣷⡀⠻⢿⣿⣿⠿⠟⠀⠀⣼⣿⣿⣿⣿⣿⣿⣿⣿⢗⡉⠀⢸
⣿⣿⣷⣤⣀⡀⠀⠀⣀⣤⣾⣿⣿⣿⣿⣿⣿⣿⣿⣿⣤⣤⣤⣾",
    "⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⠿⠿⠿⠿⣿⣿⣿⠿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⡿⢟⣛⢭⢛⣭⣶⣿⣿⣿⡿⠒⠉⠳⢩⣶⣮⡻⣿⣿⣿⣿⣿⣿⣿
⣿⣿⡟⣼⣿⠏⢀⣾⠟⠛⠛⢿⣿⣾⠫⠙⢲⠈⣿⣿⣷⢹⣿⣿⣿⣿⣿⣿
⣿⣿⣇⢿⡇⢰⣿⣏⣙⣏⣑⣾⣿⣿⣷⣶⡿⢀⣿⣿⡟⠸⠿⢿⣿⣿⣿⣿
⣿⣿⣿⡌⢿⣄⠙⠁⠀⠀⠀⠈⠉⠛⢿⣿⠃⢸⣿⡿⢁⣿⣿⣷⣮⡻⣿⣿
⣿⣿⣿⣿⣦⣉⠁⠀⢀⠀⠀⠀⠀⠀⡸⠟⢀⡀⠉⠀⢸⣿⣿⡿⢿⣷⢹⣿
⡿⣛⡛⠛⠿⣿⣿⢆⡎⠀⠀⠀⢒⣊⣤⣠⣾⣿⣦⠀⠀⠻⡻⡻⠀⢻⡇⢿
⢱⠛⢵⠄⠀⠈⢣⠋⠀⠀⠀⣼⡿⠟⠋⣨⣿⠿⠿⠇⠀⠀⠈⠀⠀⠀⠃⢸
⣜⢄⠀⠀⠀⠀⠀⠀⠀⠀⣠⣤⣤⣶⠟⠛⣕⣛⣛⣓⡂⠀⠀⠀⠀⠀⠀⣼
⣿⣷⣥⣂⠄⠀⠀⠀⢀⣄⣉⣉⣉⣠⣴⢸⣿⢟⠛⢿⣿⠀⠀⠀⢠⠀⢰⣿
⣿⣿⣿⣿⣿⢏⣾⣿⡗⠙⠛⠛⠛⠋⠁⡘⣿⣄⠀⣸⡟⠀⢀⣴⣿⣷⣿⣿
⣿⣿⣿⣿⡫⠬⠭⠭⠀⢀⣤⣶⣶⣶⣶⣶⣮⣭⣭⣭⣤⣴⣿⣿⣿⣿⣿⣿",
    "⣿⣿⣙⣿⣿⣿⢿⣿⣿⣿⡿⣿⣿⣿⣿⣿⣿⣿⣿⣿⢟⣿⢿⣿
⣿⣿⣿⢿⢿⢕⠕⣽⣿⣿⡿⣒⠛⢿⣿⣕⠝⣿⣿⣽⣕⣕⣵⣿
⣿⣿⡖⣑⣽⣷⣾⡿⠟⠛⠐⠿⠀⠘⠛⠻⢿⣚⢯⡪⡪⣻⡿⣿
⣿⢿⢮⣾⢡⡆⢁⠄⢀⡴⠶⠒⢶⡄⠀⠀⠈⠀⢠⢟⢾⠝⣮⣾
⣷⣕⣡⣿⡧⠁⠃⠀⠘⢷⡾⡷⡟⢁⡀⠀⠀⠀⠙⣷⣯⣴⣿⣿
⠿⡿⣿⣿⠇⠀⠀⠺⠟⠢⣅⣡⡴⠛⠋⠀⠀⠀⠀⢹⣿⡫⡫⣻
⣮⣊⣡⡇⠃⠀⠀⠀⠶⠛⠉⠈⠑⠿⠂⠀⠀⠀⢀⣘⢿⣿⣿⣿
⣿⣿⣿⣻⡶⡀⠀⠺⢯⡷⠀⠀⢰⣽⡿⠆⠀⠀⠀⣉⣼⣿⣿⣿
⣿⣿⣯⣊⣢⡗⠆⠀⠀⣀⡄⣀⣀⡄⣤⠖⠀⢀⣼⣿⡿⣿⢿⣿
⣿⡿⡿⡟⣿⣿⣦⣴⣦⣤⠀⣀⢀⣤⡀⢔⣼⣯⡪⣫⣮⣪⣾⣿
⣿⣮⡮⡾⡢⢹⡕⢝⣿⣿⣷⣶⢿⣿⢟⢿⣿⡯⡪⡿⡻⣿⣿⣿
⣿⣿⣿⣶⣶⣿⣿⣿⣿⣷⣿⣷⣵⣫⣵⣿⣿⣿⣮⣮⣾⣿⣿⣿",
    "⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣿⢿⣭⠽⣿⣿⣿⣿⣿⢫⣷⣶⣾⣝⣿⣿⣿⣿⣿⣿
⣿⣿⣿⢫⣶⢍⣭⣵⠶⢾⣷⣦⣌⣛⣻⣭⠵⠻⢿⣿⣿⠏⢸⣿⣿⣿⣿⣿
⣿⣿⣿⢃⣽⣿⣟⣕⣿⠗⡟⠿⣿⡷⢕⡻⠿⠆⣤⡷⣑⣥⣿⣿⣿⣿⣿⣿
⣿⣿⠇⣾⢟⣕⣾⡿⠃⣡⠴⠒⣥⣾⣿⣿⣿⣿⡫⡡⡻⣿⣿⣿⣿⣿⣿⣿
⣿⣇⠟⡿⣾⣟⡙⢀⣾⣕⣔⣼⣿⣿⣿⣿⣿⣿⣿⣪⣪⢜⣫⣭⡻⣿⣿⣿
⣿⣿⣷⡨⣿⣷⣤⡞⣽⣿⣿⡿⡻⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⡿⢇⣿⣿⣿
⣿⣿⣕⠟⣫⡑⢵⣿⣶⣭⢛⠯⡪⡪⢟⣿⣿⣿⣿⣿⣿⣿⡵⡈⣿⣿⣿⣿
⣿⣿⣿⣿⣿⡇⡏⢾⢷⣭⣚⣿⣷⣹⡌⣝⡻⢿⣿⣿⣿⣿⣯⡦⣯⢻⣿⣿
⣿⣿⣿⣿⣿⡟⣼⡸⡆⠻⢻⢿⣿⣿⣮⣟⣿⣷⣾⣽⣿⣿⣿⢑⣛⣼⣿⣿
⣿⣿⣿⣿⡏⣶⡉⠻⣿⣷⣦⣄⠫⢛⣿⣿⣿⣿⣿⣿⡿⡪⡚⣾⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣮⣴⣮⡻⣿⣿⣿⣧⣾⠃⠊⣷⡹⡫⡫⡻⣾⣿⢎⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣿⣾⣝⡻⠝⢝⢗⢞⡿⠣⣏⢬⣾⣮⣵⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣷⣶⣤⣤⣌⣫⣾⣿⣿⣿⣿⣿⣿⣿⣿",
    "⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⢫⣽⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⠿⣿⣿⡿⠃⣿⣿⣧⡻⣻⢟⣵⡹⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⡏⣮⡻⡏⣿⣮⣕⣒⣼⣿⣿⢫⡝⣏⢷⣭⣅⡫⢵⡆⣿⣿⣿⣿
⣿⣿⣿⣿⡇⣿⢛⣂⣿⡿⣛⣛⡛⠟⢓⢽⣿⣷⡷⢍⣵⣾⣷⡅⣿⣿⣿⣿
⣿⣿⣿⡿⣣⣥⣝⣫⣵⣖⣿⡇⠉⢶⡝⣶⣶⣥⣶⣿⣿⣿⣿⢸⣜⣿⣿⣿
⣿⣿⡟⣼⣿⡿⠟⠋⣵⣾⣿⣿⣿⢿⡷⠏⠿⣿⣿⣿⣿⣿⣛⣬⣙⣘⡛⣿
⣟⡻⣱⣿⠟⠀⠀⣾⣿⣿⠿⠛⣶⢟⣾⣿⡆⣀⣈⣙⣫⣥⣪⡻⣿⡿⡙⣿
⡸⣿⣷⣭⡀⣠⣾⣿⡿⣫⣾⠘⣵⣿⣿⣿⡸⣿⣿⣿⣿⡿⢋⡾⣿⣷⣥⢍
⢱⢹⣿⣿⣿⣷⣿⣿⠓⠹⣫⣾⣿⡿⠛⢿⡿⣸⣿⣿⣿⣧⣿⣿⠎⣿⢕⡝
⡸⣷⡙⣿⣿⣿⢟⣵⣿⣿⡿⢟⡅⠀⢀⡴⢎⣥⣀⠉⠻⠟⠋⠑⠋⢠⢚⡇
⣷⢩⢻⣷⣿⣏⣾⣿⠟⠉⠺⠟⠁⡴⢟⣼⣿⣿⣿⡿⣀⠀⠀⠀⠀⠐⠕⣣
⣿⣷⡉⠉⠛⠉⠉⢀⣀⣤⣴⡶⢊⣥⣭⣝⣛⢿⣿⢣⣿⣿⣦⠀⣀⠀⣰⣿
⣿⣿⣷⣕⡲⢞⠿⠟⠛⠃⣴⢆⣛⢿⡿⠿⣿⣷⢡⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⡫⠌⣛⣜⣓⣤⣧⣭⣭⣮⣜⣛⣬⣭⣾⣿⣿⣿⣿⣿⣿⣿⣿⣿",
    "⣿⣿⣿⣿⠿⢿⣿⣿⣿⣿⣿⣿⣿⡿⠿⢿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⡸⣷⠉⠛⠿⠿⠿⢛⠕⠚⠋⣼⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⠿⣟⠥⠥⠴⢶⣿⣿⣷⣧⣤⣀⣠⣘⠟⣛⡫⠭⢻⣿⣿⣿⣿⣿⣿⣿
⣿⣇⠻⣮⡸⣆⢀⣿⣿⣿⣿⡿⠟⣻⣿⢿⣷⣦⡰⡷⢍⣙⡻⣿⣿⣿⣿⣿
⣿⣿⡆⠙⠿⣪⡻⣿⣿⢏⠞⠰⣿⠎⣿⡗⠨⢿⣷⡐⢋⡑⣶⣿⣿⣿⣿⣿
⣿⣿⡇⡄⠈⢛⣵⣼⣿⣎⣡⣴⣶⣿⠟⠛⠛⣡⡗⣁⠁⠊⢿⣿⣿⣿⣿⣿
⣿⢫⣦⠻⣦⠤⣭⠾⣿⣿⠟⣫⡭⠀⠀⠀⠀⡩⠫⢻⣿⣶⣄⠙⣿⣿⣿⣿
⡇⣿⡿⠃⠈⠙⠛⠋⣉⣀⣠⠬⠒⠊⠀⠀⠀⠀⢀⣤⣶⣶⣝⠁⢸⣿⣿⣿
⣜⡨⢅⣤⢢⣿⣶⣶⣤⣤⣤⣤⣴⡢⡪⡀⠀⠚⣈⠻⠟⠛⠉⠠⣾⣿⣿⣿
⣿⣿⣿⡏⢾⣿⢋⣥⣶⣶⣶⣶⣶⠌⠈⢀⣀⣤⣍⡰⠆⠀⠀⠑⢿⣿⣿⣿
⣿⣿⢏⣾⣿⠃⢘⣛⣛⣛⣛⣛⡋⠀⣴⣿⣿⣿⡿⢛⠓⠀⠀⠀⠈⠻⣿⣿
⣿⣿⢸⣿⠏⠀⠈⢿⣿⣿⣿⡟⠀⠸⡿⠿⡿⠛⠁⠈⢷⣦⢠⣤⡠⣔⠌⢿
⣿⣿⣧⡀⠀⠀⠀⠀⠐⠒⠶⠶⠀⢠⣾⠏⣾⣿⡿⠂⠀⠉⠾⠛⠣⡻⠃⢸
⣿⣿⣿⣿⡰⠿⠢⠾⠷⣂⣤⣶⣿⣮⣤⣄⣀⣀⣀⣀⣴⣿⣶⣦⣤⣤⣴⣿",
    "⣿⣿⣿⣿⣿⣿⣿⣿⠿⠿⠿⢛⣭⣶⣶⣶⣭⣝⡻⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣶⣔⣒⣒⠛⣩⣴⢿⠫⣽⣿⡿⢿⣿⣿⡜⢿⣿⣿⣿
⣿⣿⣿⣿⣿⢟⣫⣴⠿⢿⣿⡕⠒⠿⣟⢈⣿⣿⣿⣇⠈⠻⠿⢿
⣿⣿⣿⢟⣵⣿⣷⣾⡿⢃⣋⢕⡲⢾⣿⣿⣶⣿⡹⣿⡄⢀⡠⣴
⣿⡿⣳⣿⣿⣿⣛⣵⣦⢻⣿⣷⣝⡿⣿⣿⣿⣿⣷⡝⠿⢔⢭⣼
⣿⢱⣿⣿⣿⣿⣿⣿⣿⣧⡻⣿⣿⣿⣿⣿⣿⣿⣿⣿⡀⢦⡤⡻
⡇⣿⣿⣿⣿⣿⣿⣛⣭⣭⡻⣮⣽⣿⣿⣿⣿⣿⣿⣿⡇⠘⣱⡇
⡇⣿⣿⣿⣿⡿⣳⣿⣿⣿⣿⡞⢿⣿⣿⣿⣿⣿⣿⣿⠇⠀⡿⣸
⣷⢹⣿⣿⣿⢣⣭⣛⣛⣛⣭⡄⠀⢻⣿⣿⣿⣿⡿⣣⣶⣶⣄⢻
⣿⣎⢿⣿⣿⡸⣿⣿⣿⣿⠟⠁⠀⣸⣿⣿⡿⣫⣾⣿⣿⣿⢟⣼
⣿⣿⠷⠙⠻⢷⣍⡉⠉⠀⣀⣠⣶⣿⡿⠛⢼⣿⣿⡿⢛⣵⣿⣿
⡏⠶⠿⠿⠂⣀⣈⣍⣙⣛⣛⣉⣉⣠⣄⣠⡀⠉⢁⣴⣿⣿⣿⣿",
    "⣿⣿⣿⣿⡿⠿⡿⠿⣛⣛⡻⠿⣿⡿⢟⡻⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⡟⣵⡾⢋⡾⠛⠁⠀⠉⠉⠒⠚⠛⢁⣤⠭⠛⣛⣭⡝⣿⣿
⣿⡟⣼⢏⣀⡈⢁⡤⠀⠙⣶⠀⠠⣔⡒⠋⠀⠰⠞⠋⠁⢾⣿⣿
⣿⣧⢣⣿⠋⠀⣿⠀⢠⡀⢿⡀⠀⠀⠉⠑⠲⢤⡀⢀⠚⠎⢿⣿
⣿⡿⡘⣇⠰⡇⠻⠸⠈⢷⡈⠛⠒⠤⠄⠙⠂⠀⠙⣆⢣⠀⣼⣿
⣿⢱⣇⠌⠳⣌⠀⢠⡶⡄⣴⢦⢲⣄⠀⢀⣀⠀⠀⠈⠈⣷⢹⣿
⣿⡗⡉⢒⠄⠘⣆⠈⠛⠁⠙⠋⠀⢻⣆⠀⠀⠁⠈⣿⠀⡇⣾⣿
⣿⡜⠵⡉⠳⣄⣈⠉⠒⠒⠀⢤⠠⢦⣉⠓⠒⠂⠀⠘⣧⡀⣸⣿
⡏⠀⠀⠀⠘⢮⡁⠀⠀⠀⠀⠈⠳⠀⠀⠉⠉⠉⢉⠒⢊⡻⢎⣿
⣿⣦⣀⠀⠀⠀⠈⠑⠦⣰⣦⣤⡀⢀⣒⠢⠬⠥⠁⢸⣿⣿⣿⣿
⣿⣿⣿⣷⣦⣤⣴⣿⣿⣿⣿⣿⣿⣿⠃⠀⠀⠀⢠⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣷⣤⣤⣴⣿⣿⣿⣿⣿⣿",
    "⣿⣿⣿⣿⣿⡿⢫⠶⠆⠙⠿⠿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⢟⣡⣴⣿⣿⣿⣿⣿⣶⣮⠙⠻⠿⣛⣛⣛⡻⣿⣿⣿⣿⣿⣿⣿
⣿⡿⣫⣴⣿⣿⣿⣿⡿⠿⠿⠿⠿⠋⣰⣾⣿⣿⢟⣭⣾⣿⣿⣿⣿⣿⣿⣿
⡿⡘⠿⠿⠿⠿⠋⡅⠒⣾⣿⢣⣤⡀⠻⠿⠋⢴⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣧⠻⣗⣲⣾⣶⣤⣤⣬⣭⣴⡿⢹⣷⠀⠀⠀⢃⣼⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣷⣶⣶⢰⠏⠉⠉⠩⣭⢉⡠⠟⠃⠀⠀⠀⣨⡉⢻⣿⣿⣿⣿⣿⣿⣿⣿
⣿⡡⠶⢮⡁⡆⠀⠀⠀⢘⡼⠁⡀⢴⣶⠎⣁⡈⠐⣮⢹⣿⣿⣿⣿⡿⣿⣿
⡏⣾⠿⠓⣰⠘⢦⣤⠤⠞⠀⣼⣜⠷⠐⡛⠛⠃⢀⠑⠈⠙⡻⣿⡟⣼⢸⣿
⣏⠶⢖⢨⡅⡾⡢⠒⣋⡠⠤⣔⠶⠝⣧⡝⢿⣶⣼⡿⠀⠸⠟⢘⣼⢿⡮⢻
⣿⣿⣿⡜⠁⣧⠛⣛⠿⣦⣥⠼⠃⡘⢃⣴⣶⣶⣤⡀⢀⣀⡠⣝⡻⣮⠀⣾
⣿⣿⣿⡿⣠⠀⣿⠀⣉⣒⢰⠿⢂⡞⣼⣿⣿⣿⣿⡸⣿⡿⠃⡈⡡⠋⣸⣿
⣿⣿⣿⢣⠟⣠⠰⢾⣿⣿⣷⣶⣿⠧⢫⣶⣶⣶⠙⣿⣶⣦⠀⠀⠀⣰⣿⣿
⣿⡿⣛⣤⣛⠋⠀⠀⠉⠉⠭⠕⠂⠀⠈⠛⠛⠋⠐⢟⣛⣁⡀⠀⠘⣿⣿⣿
⣿⣜⣛⣛⣛⣛⣓⣀⣀⣀⣤⣴⣶⣶⣶⣿⣷⣦⣐⣛⣛⣛⣛⣓⣂⣸⣿⣿",
    "⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⢿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⡇⡇⠿⠿⢿⣿⣿⡿⣫⠙⣿⣿⣿⣿⣿⣿⣿
⣿⣿⡟⣵⣾⣿⠿⠷⢮⣫⠞⣡⣾⣿⣿⣿⣿⣿⣿⣿
⣿⣿⢈⠈⣿⡇⡉⢻⢸⡧⠤⠭⠭⣛⢿⣿⣿⣿⣿⣿
⠫⠵⠶⣾⠟⣻⣶⠶⠊⠀⡀⠈⢉⢞⡇⣿⣿⣿⣿⣿
⣄⠀⠠⢃⣀⣀⣀⢀⡠⠜⡠⠄⠀⣉⠐⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⢣⣶⣿⣦⢐⡊⠀⠀⢸⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⠸⢿⣷⣭⣶⡌⠉⣡⣾⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣦⣍⣉⣉⣠⣾⣿⣿⣿⣿⣿⣿",
    "⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⡇⡎⠻⣿⣿⣿⡟⡜⣿⣿⣿
⣿⣿⣏⢮⡻⣿⣿⢱⢹⣿⣿⣿⣿⣿⡜⡄⢹⣿⡿⣱⠃⣿⣿⣿
⣿⣿⣿⡎⣷⢹⡿⣸⢸⣿⣿⡿⠿⣛⣓⢱⢃⢿⢣⡏⢰⣿⣿⣿
⠿⠿⣿⣿⡸⣇⢇⠋⢸⢟⢕⡜⣿⡿⡫⠁⡜⡜⡼⢀⢟⣵⢹⣿
⣮⣝⡲⣭⡃⣿⣼⢸⠈⣠⠊⣰⢫⣾⠁⠀⣧⢳⢣⣴⡿⣣⣿⣿
⣿⣿⣿⣮⡻⣾⡿⢈⣼⢣⣶⣦⣿⠃⠀⠸⠿⢜⣼⠏⠀⠘⣿⣿
⣿⣿⣿⣿⣿⣜⢱⣿⢣⣿⣿⠟⡘⣷⢖⣫⣭⠞⠁⢀⡀⠀⣿⣿
⣿⣿⣿⣿⣿⣧⠙⠟⣠⣍⢀⣈⢇⡟⡜⠛⢁⣀⠀⢺⣿⠀⣿⣿
⣿⣿⣿⣿⣿⣿⣷⢄⣼⡿⠓⢒⣫⡠⠥⣀⣉⡁⣠⣿⡿⢀⣿⣿
⣿⣿⣿⡟⣭⠵⢶⣿⡿⢁⣾⣿⣿⢏⣾⡟⠋⢻⡎⢻⠇⣼⣿⣿
⣿⣿⣿⣿⣜⠦⣀⣹⢁⣾⣿⣿⣿⡸⣿⣄⠸⠟⢁⡞⣰⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣶⣶⣿⣿⣿⣿⣿⣷⣝⡻⠷⠒⢋⣴⣿⣿⣿⣿",
    "⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⠿⣛⢉⣽⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⠿⣛⣭⣒⢓⣴⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⠋⢙⠋⣠⡶⠶⠄⢑⢫⣭⣭⣛⢿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⡿⣃⡑⠻⣿⣔⠾⠮⢀⣼⠇⠑⢿⢿⣷⢹⣿⣿⣿⣿⣿⣿
⣿⣿⣷⡕⣚⣤⣾⣿⣿⣿⡿⠧⣶⣤⠀⢛⣻⡎⣿⣿⣿⣿⣿⣿
⣿⣿⣿⠇⣿⣿⣿⣿⣿⢟⡾⣟⢮⣝⡻⡄⢻⢣⣿⣿⣿⣿⣿⣿
⣿⡟⣵⢫⢸⣿⣿⣿⣿⢸⡇⣿⣷⣹⠟⠀⢰⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣮⣜⣓⣙⠿⣿⣿⣜⠷⢟⣵⠆⠀⢠⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⡿⣛⣛⡲⢭⣭⠭⣛⠋⠀⠀⠙⢿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⡏⣾⣿⣿⣿⣷⣶⣿⣿⣿⣆⠹⣷⣤⡈⠻⣿⣿⣿⣿⣿
⣿⣿⣿⣷⣌⣙⣛⠉⣹⣿⣿⣿⣿⡿⣰⣿⣿⣷⠀⢹⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣧⡻⠿⠿⢟⣛⣵⣶⣶⣮⣉⣠⣾⣿⣿⣿⣿",
    "⣿⣿⣿⡿⢿⣿⡿⣫⣭⡻⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⡟⣵⣾⣷⢎⣾⣿⡟⣇⢿⡿⢟⣛⢿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⡟⣼⣿⣿⡏⣾⣿⣿⢱⣿⣷⣾⠿⢿⣷⠹⢟⣫⣭⣝⡻⣿⣿⣿⣿⣿⣿⣿
⢇⡟⣿⣧⢃⢿⣿⣿⣇⢿⡟⠵⠛⣭⣵⡎⣿⣷⢹⣿⡏⡎⣿⣿⣿⣿⣿⣿
⢸⣿⣜⢿⣷⡕⠍⠛⠉⠀⠀⠀⠀⠀⠉⠑⠻⠣⣿⢟⣼⢃⣿⣿⣿⣿⣿⣿
⣧⡛⠋⠁⠀⠀⠀⠀⠰⣞⡭⠀⠀⠀⠀⠀⠀⠀⠀⠟⠁⣾⣿⣿⣿⠿⢟⡛
⣿⣿⣶⣾⠇⠀⡠⣤⡀⣨⡲⣵⠁⠀⠀⠀⠀⠀⠀⠀⠀⢈⢩⣵⡰⡿⣫⣾
⣿⣿⣿⣿⠀⡪⣾⡏⡼⣫⣷⡕⠀⢀⣴⣶⣶⣦⣤⣄⡀⣿⣮⡻⣫⣾⣿⣿
⣿⣿⣿⣿⠀⠨⣺⣿⣷⣿⣿⢁⣴⣿⣿⣿⢟⡭⠭⣝⢷⡌⢩⣾⣿⣿⣿⣿
⣿⣿⣿⣿⣇⠀⣨⡿⣿⢿⡏⣾⡇⢿⣿⡇⡏⠁⠀⣸⢸⣿⢸⣿⣿⣿⣿⣿
⡟⣭⡶⠶⣒⣭⡟⣵⣿⢸⢡⡙⢷⣤⡉⣷⣝⣒⣚⣵⣿⠏⣛⢿⣿⣿⣿⣿
⣿⣶⣭⢻⣿⢏⣾⣿⡿⠘⠘⣿⣶⣭⣭⣿⣿⣿⣿⠟⡁⣚⠿⣣⣿⣿⣿⣿
⣿⣿⣿⣧⣛⠿⠿⢟⣵⣤⣀⣈⡛⠿⠿⠿⣛⣛⡉⡸⣷⢹⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣷⣝⣫⣾⣿⣶⣿⣿⣿⣿⣿⣿⣿",
    "⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⢫⡎⠹⢿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⡟⣼⣇⠀⠈⢿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⢣⣿⣿⠀⢀⡀⠈⢛⣩⣵⣶⠶⠂⢹⣿⣿⣿
⣿⣿⣿⠿⠿⢟⣃⠋⣶⣶⣄⣿⣢⡀⢺⣿⠟⠋⠀⠀⣸⣿⣿⣿
⣿⣏⢶⣿⣿⣎⢯⣶⠋⣉⠑⢌⢾⣇⣨⠥⠀⠀⠀⣰⣿⣿⣿⣿
⣿⣿⣷⣄⠀⣀⣼⡇⠐⠉⢠⢸⢸⡿⣥⣤⣤⡀⠰⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣷⣄⢄⣽⣦⣀⡠⣪⣞⡿⠛⠛⠉⠀⠀⢻⣿⣿⣿⣿
⣿⣿⣿⣿⣿⡿⣰⡝⣽⠛⣿⣯⡯⡻⠷⠀⠀⠀⠀⠀⢻⣿⣿⣿
⣿⣿⣿⣿⣿⡇⣿⠜⠁⠈⠙⢛⣃⡻⠿⠿⣶⣦⣄⠀⠈⣿⣿⣿
⣿⣿⣿⣿⣿⢸⡏⠀⠀⣀⣴⣿⣿⣿⣿⣿⣶⣶⣭⣭⣶⣿⣿⣿
⣿⣿⣿⣿⣿⣷⣤⣶⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿",
    "⣿⣿⣿⣿⣿⠿⢿⣿⣿⡿⣫⡄⠙⣿⣿⣿⣿⣿⡿⠿⣿⣿⣿⣿
⣿⣿⣿⣿⡇⠐⣕⢝⠿⣱⣿⣿⡄⠘⡿⢟⣫⣵⡾⠃⣿⣿⣿⣿
⣿⣿⣿⣿⡇⠀⠘⡇⣵⢏⣶⡈⢿⡄⠈⢻⡿⠋⠀⠀⣿⣿⣿⣿
⢟⣛⣫⣭⡅⣤⣄⢚⠭⠼⠿⢧⣤⡙⢀⣤⡄⠀⠀⠰⣿⣿⣿⣿
⣧⡻⣿⣿⣷⢈⢟⣕⣭⣭⡉⡱⣝⢿⣿⡟⢁⣴⣿⣿⣶⣶⠭⣻
⣿⣷⣝⠛⢁⡇⡟⠁⣀⠀⠈⠢⠬⢳⢹⣿⡆⠹⢿⡿⠋⢠⣾⣿
⣿⡿⡋⠺⠿⡇⡇⠁⠉⠀⠀⠀⠀⢸⢸⣿⣿⣿⠶⠀⠰⣿⣿⣿
⣿⡘⠛⠓⢂⢇⢈⠢⠤⠄⠀⠀⢀⡼⣸⡿⠁⣠⡀⠰⣿⣮⡻⣿
⣿⣿⣦⡀⣾⢗⣵⣕⠤⠤⠤⠴⣫⣾⣿⣇⠸⣿⣧⠀⠀⠉⣙⣼
⣿⣿⣿⢱⣿⣘⣫⡤⠉⠙⣿⣿⠋⣁⡈⠻⠇⢹⣿⡆⠀⣿⣿⣿
⣿⣿⣿⣜⣛⣛⣭⣤⣤⡀⠘⠃⠀⠈⢙⡻⠶⢿⣿⣿⢰⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣦⣀⣀⣴⣿⣿⣿⣷⣶⣶⣿⣿⣿⣿",
    "⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⡿⠟⠛⠛⠻⠿⠿⢟⣛⣛⣛⠿⠿⠟⠛⠛⠛⢿⣿⣿⣿
⣿⣿⠏⠀⣀⣀⠀⠀⢀⣾⣿⣿⣿⣿⣿⣆⠀⠀⢀⣀⡀⢻⣿⣿
⣿⣿⣰⣿⣿⠿⣿⡆⣸⣿⣟⣿⣿⣟⣿⣿⡰⣚⠛⠿⣿⣾⣿⣿
⣿⢟⠭⡻⠰⣉⠎⢱⠟⠛⢟⢿⣿⡟⡝⠉⢳⠁⠀⠀⠘⣿⣿⣿
⣿⠮⣒⢷⣤⣿⣄⢈⡀⢀⣜⣴⣶⣶⣵⠤⣪⠦⢠⣶⣄⢿⣿⣿
⡱⣉⢖⢿⣿⡿⠟⠣⢜⣴⣶⣭⣭⣵⣶⣿⡱⣉⢆⢝⠭⡳⣙⡻
⣿⣶⣿⣷⣦⠠⠴⣾⣿⣿⣿⣿⠟⣩⢄⡠⣡⣿⣬⡾⣒⠕⣫⣵
⣿⣿⣿⣿⠃⠿⠃⠀⠹⣿⣿⣿⠀⠁⠣⠜⠻⢿⣿⡿⠲⣉⢎⣿
⣿⣏⠶⢖⣂⣤⣀⠀⠀⠹⠿⠿⠷⠦⠤⠔⠊⠁⠀⠀⣐⢶⣿⣿
⣿⣿⣿⣷⡶⠮⣝⣓⠶⣭⠛⠻⣿⣿⣦⡀⠀⢐⣒⠮⠍⠵⢎⣿
⣿⣿⣿⣿⣄⡈⠁⠀⠀⠀⣀⣠⣿⣿⣿⣷⣄⠀⠉⠛⣹⣿⣿⣿",
    "⣿⣿⣿⣿⣿⣿⣟⡭⡻⣿⣯⣝⢿⣿⡟⡵⣪⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⠿⣫⢞⣼⡿⣸⡿⣛⢸⡟⡼⣱⣿⣿⣿⣿⣿⣿⣿⣿⠿⢿⣛⡛
⣿⣿⣟⣗⣭⣶⣿⣿⣧⢲⣦⢻⠎⢰⢣⣿⣿⣿⣿⣿⢿⡻⣝⣮⣭⣷⣶⣶
⣿⢏⣎⣾⣿⣿⠿⣛⡭⣾⡏⡔⡇⡏⣾⡿⣫⡬⣩⣞⣽⣾⣿⣿⣿⣿⣿⣿
⡿⡜⣼⣿⢟⣵⣿⣿⢸⡜⣼⣷⠁⠁⠏⠚⠫⢞⣵⣿⣿⣿⣿⣿⣿⣿⣿⣿
⢳⢳⣿⢣⣿⣿⠿⡛⣴⣾⣿⣿⣷⣤⣴⡶⢟⣅⠽⠿⢿⣿⠿⠿⢟⡕⣮⢻
⢸⢸⢣⣿⡿⣱⡘⣼⣿⣿⣿⣿⢟⣫⣵⠂⢿⡟⣭⣶⣮⠝⣴⡎⣾⣿⢸⡇
⣎⢇⣿⣿⢃⣿⡇⣹⣿⣿⢯⣄⢧⣿⢃⡷⠂⢸⣿⣿⡱⣧⠛⣼⣿⢇⡿⣸
⣿⣿⣿⣧⣭⡊⣾⣿⢟⣵⣶⠾⠟⠁⡏⣴⠾⠃⠛⠿⢗⡀⣾⣿⣿⣸⡇⣿
⣿⣿⣿⣿⣿⣿⣮⣝⣫⢐⠂⠀⡀⡸⡸⣰⣤⣴⣾⣿⣧⡬⢹⣿⣿⣇⣷⢹
⣿⣿⣿⣿⣿⣿⣿⣿⣿⣧⣃⠤⢖⣵⣧⢻⣿⣿⣿⣿⢏⣾⢸⣿⣿⣸⢇⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⡿⣛⡫⣶⡽⣛⣫⣵⣿⡟⣼⣿⢧⢏⣾⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣿⢟⢫⣷⣾⠿⣿⣾⠌⣿⣿⣿⣿⢣⣿⡫⣫⣾⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣿⣬⣵⣮⡱⢟⣤⡔⢗⣹⣿⣿⡯⢞⣫⣾⣿⣿⣿⣿",
    "⣿⣿⣿⣿⣿⣿⡿⣛⣭⣶⡮⣫⣥⣶⣮⣝⢿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣟⣾⣿⡿⣛⢿⠿⣛⢿⣿⣿⣷⣻⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣟⣾⣿⡿⢈⡉⠳⠛⣉⠁⣿⣿⣿⣷⡻⣿⣿⣿⣿⣿
⣿⡿⢿⡟⣼⣿⣿⠇⠻⠝⣀⡘⠵⠃⢹⣿⣿⣿⡷⠀⣿⣿⣿⣿
⣿⣧⠈⠃⠛⢿⣿⢠⡀⠸⣉⡿⢀⣀⡈⣿⣿⠋⠀⠈⡉⠛⢿⣿
⡟⢁⠴⠀⠀⢸⣿⢰⣮⡢⣀⢔⣵⣶⢢⣿⣿⣄⠀⢄⡙⢷⣾⣿
⣿⣁⡤⡎⢠⣿⣿⠸⠿⣣⠿⣜⠿⠟⣼⣿⣿⣿⣇⠘⣷⣤⣿⣿
⣿⣿⡇⡏⣿⣿⣿⢈⣭⢱⣶⡎⡭⣱⣿⠏⢸⣿⣿⡏⣿⣿⣿⣿
⣿⣿⣷⢱⢹⣿⣿⡸⡟⣼⣿⣧⢣⣿⢏⡆⣼⣿⡿⣘⠿⣛⡍⣿
⠿⣛⣫⣶⣎⢿⣿⡇⢣⣿⣿⡟⣼⢏⣾⢣⣿⡿⣱⣿⡛⣭⣾⣿
⣿⣶⣮⢻⡿⣮⡻⣿⠸⣿⣿⣇⠏⣾⡏⢞⣫⣵⣿⣿⣿⣮⡻⢿
⣿⣿⣑⣋⣬⣭⣝⠮⢐⣙⠿⢟⣑⣛⣚⣛⠻⠿⣱⣶⣶⣮⣭⣼",
    "⣿⣿⣿⣿⣿⠿⠿⠿⣿⣿⣿⣿⣿⣿⠿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⠏⡖⢿⣮⢻⡔⡝⣿⢱⠹⡱⣱⣿⣿⡿⣛⢿⣿⣿⣿⣿
⣿⠟⣅⣈⡿⣮⡅⣤⡄⣨⣵⣼⣾⢷⡝⣫⡵⣢⣽⣿⣿⣿⣿⣿
⢣⣤⣈⣻⡇⣤⡾⣦⡾⡎⠹⠋⣡⣾⣷⣍⢾⣿⣿⣿⣿⣿⣿⣿
⡸⣿⢧⠉⣡⡋⢿⣿⣿⣸⣠⣞⣍⣶⣿⣿⣮⣝⢿⣿⣿⡿⠛⢿
⣇⣵⣎⣮⡛⠑⠀⠉⡟⠫⠯⠿⢟⢫⡝⠛⠛⠩⢾⣿⣿⢡⣶⡌
⣿⣿⣿⣿⡟⣴⣶⡿⠊⠈⠉⠉⠑⣀⣥⣀⢾⣿⣶⣭⢝⠘⠻⡇
⣿⣿⣿⣿⢸⡿⠋⢀⡠⠀⠀⠈⠩⠽⠿⣡⣾⣯⠙⢓⡝⣀⠀⣸
⣿⣿⣿⣿⡜⣿⣿⡿⠁⣠⣴⢱⡟⣵⡿⣈⡛⠫⣾⠟⠑⠿⣱⣿
⣿⣿⣿⣿⣿⢎⣻⣧⣾⣿⢋⣁⢈⣋⠾⣫⠖⠀⣶⡶⢀⣴⣿⣿
⣿⡿⢟⣛⣛⣼⣿⡢⣭⣭⣭⣉⣁⠉⠀⢲⣿⣄⣁⠸⢿⣿⣿⣿
⣯⣊⠤⢝⣛⣛⣭⣵⣿⣿⣿⣿⣿⣿⣿⣮⣝⣛⣛⠭⢅⡩⢻⣿",
    "⣿⣿⣿⣿⣿⣿⣿⢟⣫⢻⣿⣿⣿⣿⣿⠿⡻⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⠿⡻⣿⣧⢻⡩⣾⣿⣿⡿⢟⠧⣻⢗⣽⣿⢟⠿⢿⣿⣿
⣿⢟⡑⠱⠱⣫⣵⣿⡟⣀⣭⣭⣾⣿⣿⢏⡾⠛⢿⣷⣭⢳⣮⢻
⣏⢮⠀⠀⠰⣿⡿⢋⣾⣿⣿⣿⣿⣿⣿⠆⢊⣴⣿⢏⡶⠟⢏⣾
⣿⣆⠀⠀⣣⡄⡀⣀⠉⠛⠿⠿⠟⠛⠁⠀⡫⠕⣪⣎⠧⠀⣠⣿
⣿⣿⣷⣤⢛⣫⣴⣿⣧⡱⠲⠖⠀⠀⢀⣴⣶⣝⢿⡿⠑⢰⣿⣿
⣿⣿⣿⣿⣷⢍⢩⠉⣰⠋⠉⠀⠀⢠⣿⣿⣿⠿⠎⠁⠀⣾⣿⣿
⣿⣿⣿⢫⣶⢸⣗⠉⠁⢀⠀⠀⠀⠀⠛⠿⠁⠀⠀⠞⠸⣫⢻⣿
⣿⣿⣇⢿⣿⣧⡻⣧⣶⣯⣴⣦⣦⣠⣷⠂⠒⠋⢶⡆⠈⢁⣿⣿
⣿⣿⢟⠌⠛⠛⠋⣀⣭⣛⡻⠿⠛⠋⠁⠀⢀⣴⣷⣤⣬⣊⣿⣿
⣿⣿⣶⡏⢞⣥⣾⣿⣿⣿⣿⣿⣶⡰⣠⣬⣣⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿",
    "⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⢟⣫⡝⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣿⢫⣛⢵⣿⡏⢘⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⢟⡻⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣿⢇⣭⣾⡿⢰⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⢏⣾⡇⣿
⣿⣿⣿⣿⢟⣭⠋⢶⡕⢎⣿⣿⡇⢾⣿⣿⣿⣿⣿⣿⣿⣿⡯⡒⢊⣿⢁⣽
⣿⣿⣿⡿⡘⠟⠀⠀⢴⣿⣿⣿⢠⣀⣽⣿⣿⣿⣿⣿⢫⡫⣾⣷⣾⢏⣾⣿
⣿⢟⣵⠞⢁⣤⣤⡍⣞⢭⡝⣿⠐⣶⣶⣮⣭⣛⠿⠃⠀⢠⣿⣿⠋⣀⣽⣿
⣿⣌⢶⡀⢿⣿⠿⢿⣜⢷⡾⠃⣰⡯⢛⣿⣟⠋⠀⠀⣠⣿⡿⢣⣿⣿⣿⣿
⣿⣿⣎⢷⠀⣶⣿⠗⠁⡄⣴⣾⣿⡿⡛⠛⠁⠀⠀⠀⣿⢏⣛⣪⣿⣿⣿⣿
⣿⣿⣿⣔⠾⠟⠁⠀⢠⣿⣮⣛⠋⠼⠍⢬⠇⠀⠀⣠⡒⣫⡝⢟⡻⣿⣿⣿
⣿⣿⣿⣿⣿⣶⡄⠴⠃⡻⠿⠿⠃⠓⢐⠂⠀⠀⠰⠋⠀⠻⠁⠸⡿⢸⣿⣿
⣿⣿⣿⣿⡿⣫⣾⣷⡸⣿⡶⠖⠛⢛⣁⡀⠀⠰⣄⣀⣀⠐⠂⠀⣀⣿⣿⣿
⣿⣿⣿⡟⣤⣝⠿⠋⠀⢲⣶⡾⠛⡁⠀⠈⢴⡗⡘⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⡿⢘⡿⠟⠁⠀⠀⣴⠶⠆⠀⠈⠁⠀⠈⢾⠣⢿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣯⣚⣋⣑⣛⣃⣼⣿⣶⣶⣾⣷⣦⣤⣀⣈⣓⣊⣓⣪⣿⣿⣿⣿⣿⣿⣿",
    "⣿⣿⣿⣿⢫⢖⠮⡻⢟⣛⣛⡻⢟⠫⣭⡉⠉⣙⣛⡻⠿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⢟⣯⠬⢬⡋⡞⣍⠶⣪⣾⢟⢸⣔⢾⠿⢿⢟⣛⣛⡲⢭⡻⣿⣿⣿⣿
⣿⡏⡟⣵⣇⢗⡴⣣⢮⣿⡟⣵⣿⣧⢻⣷⢹⡇⣿⣿⢫⡝⣷⡙⡸⣿⣿⠟
⣿⣧⡳⡝⡵⣋⠈⠛⣾⣿⢱⣿⣿⣿⣷⣭⢛⠑⢎⢿⣷⣾⡿⠃⡇⣶⢿⣽
⣿⣿⡿⢸⠑⢿⡄⢸⣿⡇⣿⣿⣿⣿⣿⣿⣇⢷⣮⣼⣿⣿⡴⣨⣶⢸⣿⣿
⣿⠃⠀⠈⡆⣼⣷⣌⣿⡇⣿⣿⣿⣿⣿⣿⣿⣮⡻⣯⣻⣟⢇⣿⡏⣾⣿⣿
⡏⠀⣀⣤⠈⢸⣿⣿⡌⠻⡸⣿⣿⢻⣿⣿⣿⣿⣿⣶⣶⣶⣿⡿⣱⣿⣿⣿
⣧⣺⡟⠁⠀⠀⣿⣿⡇⣼⣷⠈⠻⡜⢿⣿⣿⣿⣿⣿⡟⠘⠋⣰⣿⣿⣿⣿
⣿⡟⠀⠀⠀⣰⣿⣿⣿⡸⣿⢰⣷⣅⠈⣿⣿⣿⡿⢋⣴⡄⣰⣿⣿⣿⣿⣿
⣿⣷⡀⠀⣸⣿⣿⣿⣿⡇⣿⣧⡻⠿⢗⡸⠛⣫⣾⣿⢟⣼⣿⣿⣿⣿⣿⣿
⣿⣿⣷⣜⣿⣿⣿⣿⣿⠁⢿⣿⢇⣿⣿⡇⣾⣿⡿⣣⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣿⣷⣤⣴⣿⣿⡿⣽⣿⢏⣾⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⠳⣿⢫⣾⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣧⡀⠠⠘⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿",
    "⣿⣿⣏⠲⢮⣝⢿⣿⣿⣿⣿⢏⡎⣿⣿⢟⡛⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⢸⣷⣝⢷⡹⣿⡏⣮⣾⣧⣫⣶⡿⣱⣿⣿⣿⣿⣿⣿⣿
⣿⣿⡏⣬⣛⢿⡎⢱⠙⠥⣭⢻⣿⣿⣿⡱⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⢣⣿⣿⢗⣭⣶⣿⣿⣿⣷⣮⡻⣿⠟⢀⠩⡻⣿⣿⣿⣿⣿
⣿⡟⣼⣿⢣⣿⣿⣿⡟⣵⣶⡝⣿⣷⡑⣿⣇⢷⡝⣎⢿⣿⣿⣿
⣿⢡⣭⢆⣫⣭⣛⢿⣷⢻⣷⣿⢸⣿⣧⠸⡿⢸⣿⡸⣎⢿⣿⣿
⠏⢞⡫⣘⠉⠉⢻⣧⢻⣷⣝⣫⣾⣿⣿⡄⡾⠷⣙⣃⡫⠬⠭⢝
⣮⣵⣾⡿⡂⠀⠀⣿⢸⣕⡢⣝⢿⣿⠟⢓⣪⣭⣶⡶⠾⠟⣵⣿
⡿⢟⠛⣱⠁⣄⣠⡟⡘⣿⣿⡎⡎⣿⡦⠌⠽⣶⣾⣿⡟⣼⣿⣿
⣮⣕⣂⢇⢛⣊⣉⢾⣿⣮⠝⡻⢸⠸⣁⠀⠙⢶⣯⡙⣼⣿⣿⣿
⣿⠿⢟⡜⣜⠫⣵⣶⢆⣔⡚⣛⣥⢣⡙⢓⢠⡲⡝⡇⣿⣿⣿⣿
⣷⣭⣵⣾⣿⣿⣶⣵⣿⣿⣇⠿⣙⡳⢌⣵⣝⣫⣾⣾⣿⣿⣿⣿",
    "⣿⣿⣿⣿⣿⣿⣿⡟⣭⢻⣿⣿⣿⡟⣵⠹⢟⣛⣭⣭⢖⣼⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⢟⢿⣿⢱⡿⣸⡿⣫⢍⣾⣿⡿⠿⣿⣿⣥⡭⣻⣿⣿⢟⣭⢻⣿
⠿⣿⣿⣿⢸⡈⠏⣾⠇⣵⣶⣭⣊⢁⣤⣶⣾⣮⠛⠁⠺⢛⣭⣶⣿⢣⣿⣿
⣦⢀⠉⠻⡇⡇⣸⡏⢰⣿⡿⠿⠿⠷⠹⠿⣿⣿⣷⣄⠀⠈⢿⣿⣿⣶⣯⢝
⣿⢇⣿⣦⠠⢠⣿⡇⠒⠒⠚⠋⢉⣉⡉⣭⠾⠛⠛⠛⢀⡴⡘⢟⣫⢱⢰⣿
⣿⣮⠛⣅⡲⢜⡫⢤⡰⠒⠟⠠⣿⠿⠃⠀⠀⠀⠀⠰⡫⠫⡰⣸⣿⡏⣾⣿
⣿⣯⡊⢶⠍⠓⠲⢭⡳⣴⣶⣾⢿⣷⣶⣤⣤⠄⠀⠀⠀⢜⣁⣛⠯⡁⠿⢿
⣿⣿⡟⡬⡀⠀⠀⡷⠱⡹⠋⣴⣟⠛⢭⣭⣤⣴⣶⣶⡤⠀⠊⢉⣢⣴⣾⢱
⣿⡟⡜⡸⠀⣰⣿⣶⡆⢱⢘⣍⠶⣶⣾⣭⣛⢿⠿⠿⠁⠀⣠⣄⠹⣿⡛⠓
⡿⠃⠇⠝⡀⠙⡝⠛⣱⢣⢹⢸⣿⢎⢿⣿⡟⡁⠀⠀⠀⣠⡈⠋⠀⠀⠉⢀
⢸⡐⡜⣴⣝⡢⠭⢔⣣⡿⡸⣸⡏⢾⢜⠿⣸⠃⠀⠀⡈⠻⠃⢀⡎⡃⠀⢸
⣷⣭⣾⣿⣿⣿⣿⣿⣿⣇⢇⠟⡸⢇⢇⣶⣦⠀⠀⠠⡿⠀⠀⣊⡄⣷⢀⠹
⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣮⣑⢒⣵⣭⣭⣤⡀⠀⠀⢀⠀⣼⡿⣸⢇⣿⡆
⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣮⣛⠿⠿⢟⣁⣤⣾⣿⣶⣵⣔⡹⣰⣍⢇",
    "⣿⣿⣏⢶⣝⠫⢵⣶⡭⠻⢟⣫⣭⣛⢿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⡎⢻⣷⣄⣽⣿⣿⡟⣵⣎⡿⠈⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⢫⣾⣾⣿⣿⡿⠿⠟⣧⣈⠁⢀⣼⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⡿⣱⣿⣿⣿⣿⣃⣂⣻⣴⣿⠿⢇⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣧⡻⠧⠾⠿⢟⣛⣫⡭⢞⣧⡀⣼⡿⣛⢿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣷⣮⣭⣭⢩⣤⣤⣾⡿⢱⠿⣡⡟⠈⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⢏⣾⣿⣿⣿⡇⠵⣧⣉⢴⣶⣙⡻⢿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⢏⣾⣿⣿⡟⠻⣧⡀⠀⠉⠛⢟⢿⣿⣷⡀⠈⡿⢟⡻⣿⣿⣿⣿
⣿⣿⣿⡏⣾⣿⣿⣿⣿⣶⡿⠛⢦⣄⡀⠀⢕⠝⠝⢝⣶⡾⠟⢡⣿⣿⣿⣿
⣿⣿⣿⢸⣿⣿⣿⣿⣿⣿⣿⣦⣾⣿⣿⡆⠀⢤⣾⠞⠋⠀⠀⢻⣿⣿⣿⣿
⣿⣿⡿⡊⢿⣿⣿⣿⣿⣿⢫⣶⣿⡟⠻⣷⣀⠀⢀⣤⡀⢑⣦⡙⢿⣿⣿⣿
⣿⢫⣾⣷⡈⠻⣿⣿⣿⣿⣎⢿⣿⣿⣶⣿⣿⣯⣙⠤⣼⣿⣿⡟⠊⣿⣿⣿
⢣⣿⣿⣿⠟⢂⣀⣭⣛⡻⠿⠷⡍⠻⢿⣿⣷⣤⣽⣿⣮⣙⢿⣿⣶⣮⡻⣿
⣮⣭⣶⣶⣿⣿⣿⣿⣿⣿⣿⣿⣶⣶⣶⣶⣭⣝⣛⣛⠿⠿⣃⣬⣝⠻⢟⣪",
    "⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⡿⣛⡻⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⢫⣭⣛⣛⣵⣶⡹⠃⣿⡇⣿⣿
⣿⣿⣿⣿⣿⡏⠰⣮⣾⢿⣿⣯⡿⢟⡿⣰⡿⠁⣿⣿
⣿⣿⣿⣿⣿⣿⠀⢿⣟⣛⣭⣵⣾⣿⣿⣿⠃⣸⣿⣿
⣿⣿⣿⣿⣿⣿⠃⣼⣿⣿⣿⣿⣿⣿⡟⠁⠀⢻⣿⣿
⣿⣿⣿⡿⠛⣡⣿⣿⣿⣿⣿⣿⣿⣿⡷⠀⠀⠀⢻⣿
⣿⣿⡇⠐⠿⠿⣿⣿⣿⡿⠟⣛⣻⣿⣿⣷⠶⣮⠀⢿
⣿⣿⣿⣶⣤⣤⣤⣤⣤⣀⡹⠿⠯⠭⠥⠤⠤⠉⣀⣼
⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿",
    "⣿⠿⠿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⢟⠻⣿⣿⣿⣿
⣿⠘⢿⣆⠙⠻⠿⠿⠿⣿⠿⣛⣭⡶⠃⠀⡿⢟⣛⡻
⣿⣧⠀⢋⣴⣾⣿⣿⣿⣶⡄⠉⠁⠀⠀⣴⣾⣿⡟⣼
⣿⣿⡷⠀⠎⣿⣿⠋⠐⠎⣻⠀⠀⠀⠘⢿⡿⠋⣸⣿
⣿⣿⡧⠳⣾⠭⢟⣿⣶⡾⠋⠀⠀⠀⠀⠀⠀⠀⣿⣿
⣿⣿⢱⣿⣶⣭⣭⣭⣵⣶⡄⠀⠀⠀⠀⠀⠀⣰⣿⣿
⣿⣿⣎⠏⣾⣿⣿⣿⢏⡿⠃⠀⠀⠀⠀⠀⣾⣿⣿⣿
⣿⣿⣿⣿⣎⢭⡉⢀⡀⠀⠀⣴⣦⢹⣶⡄⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣮⢅⣾⣿⢆⣼⣿⡏⢾⢿⢇⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣇⠟⠟⣣⣿⣿⣿⣿⣶⣶⣿⣿⣿⣿⣿",
    "⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⡿⣫⡀⣹⣿⣿⣿⣿⣿⠿⣿⣿⣿⡟⠻⢿⣿⣿⣿⣿⣿⣿⣿
⣿⢱⣿⡇⠛⠉⢙⣿⣿⣿⢸⣌⠻⣿⡇⠀⡦⢻⣿⣿⣿⣿⠿⠻
⣿⡸⣿⣿⡴⣰⣿⣿⣿⣿⣎⢿⡆⠈⠛⠀⠕⠁⠛⠟⠋⠀⣰⡇
⣿⣷⡝⣿⣅⠻⣿⣿⣿⡿⢛⣈⢀⣠⣶⢀⣴⣦⣀⠀⢴⡾⢟⣼
⣿⣿⣧⢻⣿⣷⡈⠙⠛⠁⡿⠃⢸⢉⢿⣿⡿⡋⠁⠀⠀⣀⣈⢻
⣿⣿⣿⣧⡻⢿⡗⣴⣄⡸⣿⣿⣎⢷⡾⢿⡶⠶⢀⣤⣛⠿⠛⣼
⣿⣿⣿⣿⣿⣦⢸⣿⣿⣷⠈⢿⣿⠀⣩⣭⣥⡀⠙⢿⣿⡟⣼⣿
⣿⣿⣿⣿⣿⣿⢎⣿⣿⡿⠃⠀⠀⠛⠿⠿⠿⠟⠀⠀⠉⣾⣿⣿
⣿⣿⣿⣿⢫⣖⣼⣿⡟⣤⣆⠀⠀⢰⣆⢤⣀⡀⠀⢞⣴⣿⣿⣿
⣿⣿⣿⣿⣷⢸⣿⡟⣼⣿⣇⠀⠀⠘⢿⡗⣽⢿⣿⣮⡻⣿⣿⣿
⣿⣿⣿⣿⣿⣜⠟⠗⣹⣿⣿⣿⣦⣀⣀⣹⣶⣶⣝⠟⠟⢎⣿⣿",
    "⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⠟⠁⣿⣿⣿⣿⣿⣿⡿⠿⠿⠿⣿⣿⣿⣿⢟⢍⣿
⣿⣿⣿⣿⡏⠀⠀⠿⠋⣿⡿⣛⡵⠖⠀⢀⣼⣿⢟⢟⣵⢏⣾⣿
⣿⣿⣿⣿⠇⣀⣴⣂⣴⢉⡞⠉⠀⠠⠬⠿⢟⢕⣵⣿⠣⣛⡭⣢
⣿⣿⢛⠏⢺⣿⣿⣿⠿⠚⢳⠀⠀⠐⣁⡚⠵⠿⢟⣵⣿⢟⣼⣿
⣟⢛⣊⠃⣄⣿⣿⣁⣁⣤⠏⠀⢰⠿⠿⠟⠛⣩⣵⣿⡷⠶⣒⣼
⣿⢗⣴⣧⣜⡲⠿⠋⣛⣡⣶⣿⣿⣷⣤⡐⣿⣿⣍⡡⣶⣿⣿⣿
⣑⣫⣭⢕⣴⡿⣿⣿⣿⢿⣿⣿⠻⢯⠉⠛⠊⠻⢿⣿⣮⡻⣿⣿
⣿⣟⣑⣛⠉⠀⠹⣿⠇⠀⠙⢿⠀⠀⠀⠀⠀⠀⠀⢈⣭⣛⠮⡻
⣿⣿⡿⣣⣤⢆⣦⠙⠀⠀⣰⡷⠀⠀⣰⣷⢠⣄⠀⣾⣿⣿⣿⣶
⣿⣿⣜⣙⣫⡾⣣⣾⠀⣰⣿⣁⣀⣠⣿⡏⢾⢿⢇⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣧⣙⣙⣴⣿⣿⣿⣿⣿⣿⣿⣶⣶⣿⣿⣿⣿⣿⣿",
    "⣿⣿⣿⣿⣿⠿⢿⢟⣫⠭⣭⣭⡛⣛⣭⠭⣻⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⡿⣱⡿⣱⠋⢀⣼⡿⠯⣲⡞⡕⣿⣿⡿⡻⡿⢏⣮⣭⡝
⣿⡿⣱⣾⣿⢱⡏⢀⠞⣱⠞⣛⣭⣬⡾⠸⣫⣶⠿⠚⠋⢁⡾⣱
⣿⢱⣿⣿⣿⡸⠇⠀⠀⢱⣿⣿⣿⡟⠐⣼⠏⠀⠀⢀⣴⡿⣣⣿
⣿⡸⣿⣿⣿⣷⠀⢀⣤⣜⠿⠟⠋⢁⠸⠏⠀⢀⣴⠿⣫⣾⣿⣿
⡿⣱⣝⣻⡿⠁⢠⠨⢻⣿⣿⡶⠞⠛⠂⠀⠚⠋⠠⣝⠿⣿⣿⣿
⡇⢿⣿⣿⢣⣾⡜⣷⣾⣿⣧⣀⣁⠀⠀⢀⣤⣄⡀⠘⣿⣮⢻⣿
⣿⡄⠙⠛⢸⣿⣿⣮⣕⡚⠛⠉⣁⣠⣴⣿⣿⣿⣿⢠⣿⢟⣼⣿
⣿⣿⣦⡀⣠⡻⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⡿⢃⣿⣿⡸⣿⣿
⣿⢟⣭⣾⣿⣧⠈⠛⠿⣿⣿⣿⠿⠿⠿⠛⠉⠀⣸⣿⣿⡿⣸⣿
⣇⠫⠿⠻⢟⣋⣁⣠⣤⣤⡄⣰⣾⣿⣆⢀⡄⣐⣛⣛⣭⣾⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⡱⠟⠿⠻⣫⣬⣾⣿⣿⣿⣿⣿⣿⣿",
    "⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⡿⡛⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⡿⡋⣱⣶⣶⣶⡎⠻⣿⣿⣿⣿⢣⡇⣿⣿⣿⣿⣿⣿
⣿⣿⣿⡟⢝⣘⢿⣿⣿⡿⣓⡳⣌⢻⣿⡏⣾⠀⣿⣿⣿⣿⣿⣿
⣿⣿⣿⢀⢿⣉⢇⣿⣿⡸⣉⡿⣨⡆⡿⣸⡟⠀⣿⣿⣿⣿⣿⣿
⣿⣿⣿⡆⣷⣶⣿⣿⣿⣿⣶⣾⡿⠁⠃⠿⡇⢀⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⠘⣭⣶⣶⣶⣶⡍⠻⠁⡀⣾⣷⣦⡘⣿⣿⣿⣿⣿⣿
⣿⣿⡿⢣⣇⢿⣿⣿⣿⣿⠁⠀⣼⣿⠜⣿⣿⣷⡘⢿⣿⣿⣿⣿
⣿⣿⢣⣷⣝⠘⣿⣿⣿⡏⠀⠘⠉⠀⠀⣮⡻⡏⣰⣦⣤⣀⠉⢻
⣿⣷⡙⢿⣿⠗⠙⠛⠉⠀⠀⠀⠀⠀⢀⠟⠋⢀⣿⣿⣿⡟⠀⢸
⣿⡟⣴⣄⠰⢿⣿⣶⠶⠶⠿⣂⣀⠀⢀⣴⠇⢸⣿⣿⣿⠇⠀⣾
⡟⠘⠛⠛⠉⠀⡐⠒⠉⠉⠉⠀⢀⣴⣿⣿⣄⠛⠛⠛⠛⠀⣼⣿
⣷⣤⣤⣤⣤⣾⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣷⣤⣤⣤⣼⣿⣿",
    "⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⠿⠿⠛⣛⡛⡻⢿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⢟⣥⣭⣝⣛⢶⡝⡜⣷⢨⠻⣿⣿⣿
⣿⣿⣿⣿⣿⢑⠵⠶⠶⣮⣝⡳⡹⠠⠣⢟⡴⠹⣿⣿
⣿⣿⣿⣿⡇⡵⠿⠿⠿⢶⣭⡻⢂⡼⠃⡔⠾⡃⣿⣿
⣿⣿⣿⣿⡇⡾⠿⠿⠿⢷⣮⣅⠸⡇⣋⢡⣛⢰⣿⣿
⣿⣿⣿⣿⡿⣠⢄⠀⠀⡠⣍⠙⠀⠀⠈⣑⣴⣿⣿⣿
⣿⣿⡟⣵⢶⣙⣘⣴⣦⣃⣫⡾⢶⣶⣜⢿⣿⣿⣿⣿
⣿⣿⣷⡝⣣⢟⡿⢟⠿⣟⢿⡻⡱⠾⢟⣼⣿⣿⣿⣿
⣿⣿⣿⣮⣵⣭⣾⣿⣿⣮⣵⣭⣮⣵⣿⣿⣿⣿⣿⣿",
    "⣿⣿⣿⣿⣿⣿⣿⣿⣿⣟⢿⣿⡏⣶⣝⡿⣿⡿⣛⢿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣇⢻⣷⣝⢾⣮⣭⣾⣷⣮⣝⢸⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⡿⣽⣿⣎⡿⢟⣼⣿⣿⣿⣿⣿⣿⣷⣹⣿⣿⣿
⣿⣿⢻⣷⡝⡿⣝⡿⣛⢿⣿⣿⣿⣿⣿⣿⠿⠿⣿⣿⣇⢿⣿⣿
⣿⣿⡜⣿⣿⢲⣿⡇⣿⣷⡝⣿⣿⣿⡿⣱⡿⡻⣮⢻⣿⢸⣿⣿
⣿⠿⣇⢿⣿⣜⢛⡳⣝⣛⣽⡿⢛⣛⡧⣿⡸⠧⣛⣼⡏⣾⣿⣿
⢳⣇⢿⡸⣿⣇⢏⡿⠘⠿⠿⢃⢿⣹⡿⣨⣾⣶⣝⢿⢱⣿⣿⣿
⣜⠿⣷⣦⢻⣿⣷⣺⣭⡉⢉⣭⣵⡲⣾⣿⣿⣿⣿⣧⢻⣿⣿⣿
⢱⣿⡰⣁⠘⣿⡇⣙⡛⠃⠸⠿⢟⣋⢹⣿⡿⣹⣿⣿⠈⣿⢟⢿
⣷⣭⣛⣛⡄⣿⣿⣝⢿⣇⢸⣿⡿⣫⣿⣿⣧⡻⠿⠕⣿⡌⣸⢸
⣿⡱⣶⣭⣾⣿⣿⣿⣷⣭⠤⠵⠾⠿⣿⣿⣿⣿⣦⠈⣛⣛⣵⢹
⣿⣿⣮⡻⠿⢟⣛⣭⣵⣶⣿⣿⣿⣏⠾⠿⠿⢟⣫⣮⣟⣻⣵⣿",
    "⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⡿⠿⣿⠿⠿⠿⢿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⠿⣛⣭⣶⣪⣵⣶⣵⣕⣕⢕⢌⢿⣿
⣿⣿⣿⣿⢟⣵⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣷⢏⣶⢹
⣿⣿⡿⣱⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⡇
⡿⣛⢣⣿⣕⣨⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⢇
⢣⣿⠸⣿⣿⣿⣿⣿⣿⣿⡿⢿⣿⣿⣿⣿⣿⣿⡟⣼
⡸⣿⢰⡹⣿⣿⣿⣿⣿⣿⣮⣴⣿⣿⣿⣿⣿⢟⣼⣿
⣷⡹⣎⢿⣮⣛⠿⣿⣿⣿⣿⣿⣿⣿⠿⣛⣵⡎⣿⣿
⣿⣿⣶⣾⣿⣿⣿⣶⣮⣭⣭⣭⢅⣤⣾⠿⣫⣾⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣏⣒⣛⣭⣶⣿⣿⣿⣿⣿",
    "⣿⣿⣿⢩⣝⡻⢿⣿⣿⣿⠿⠿⠿⠿⣿⣿⣿⡿⠟⣋⡍⣿⣿⣿
⣿⣿⣿⡏⣿⣿⣷⣮⡍⣾⣿⣿⣿⣷⡄⠉⣡⣶⣿⣿⠀⣿⣿⣿
⣿⣿⣿⣷⢹⣿⣿⣿⡇⣿⣿⣿⣿⣿⠃⢰⣿⣿⣿⡇⡸⣵⣮⢻
⣿⣿⣿⣿⡎⣿⣿⡏⡿⢸⣿⣿⣿⡟⠰⡏⣿⣿⣿⠀⣰⢿⡏⡇
⣿⢟⣭⢻⣿⣜⢿⣷⣕⠎⣿⣿⣿⠃⠖⣱⣿⠿⣁⢰⢣⢸⣇⡇
⡟⣾⡏⡳⠙⢿⠃⠈⢙⡻⠜⠿⠟⠐⠚⠩⠀⢀⣠⣴⢣⡿⡜⣼
⡇⣿⣹⢣⡎⣃⠀⢠⠈⢛⣛⣣⢒⣒⣋⠀⠸⣿⣿⡏⣾⡟⣼⣿
⣷⢻⣿⡜⣿⣜⣠⡥⠄⠀⠉⢵⡎⡉⢡⣄⠐⠲⣟⡼⢟⣼⣿⣿
⣿⣎⢿⣧⢻⠫⠵⠚⠉⣁⠠⠘⠔⢠⣤⣁⠀⠈⠁⠈⣿⣿⣿⣿
⣿⣿⣎⠻⣎⢧⠂⠘⣿⣿⣿⡆⠀⣤⣽⠟⠁⡀⠠⣼⣿⣿⣿⣿
⣿⣿⣿⡷⠮⠕⠢⢄⡻⣿⣿⣷⣰⣿⣿⣶⣤⣀⠀⣤⢒⣹⣿⣿
⣿⣿⣿⣬⣑⣚⣠⣤⣴⣾⣿⣿⣿⣿⣿⣿⣿⣿⣿⣶⣿⣿⣿⣿",
    "⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⢟⢿⣿⣿⣿⣿⣿⣿⣿⣿⣿⡿⠿⠿⠿⠿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⢃⣿⡌⢿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣮⡻⡝⣒⠉⠉⠛⠿⣿⣿⣿⣿
⣿⣿⠇⣾⣿⣿⣌⢻⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⢾⣿⣿⡷⢆⡆⢈⣿⣿⣿
⣿⡟⢴⣿⡿⣫⣿⣷⣝⡻⠿⠿⠿⡿⢟⣛⢛⣵⠇⢉⣶⡾⠋⣠⣾⣿⣿⣿
⠫⢒⠝⡋⠾⢛⡻⣿⠟⠋⣀⡄⣿⠎⢉⣿⣿⣿⣿⡋⣁⣤⣾⣿⣿⣿⣿⣿
⣧⣵⣷⣵⣷⡜⣿⡀⣀⣾⡿⢟⣛⡭⢻⣿⣿⣿⣿⡇⢹⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⡟⣵⣾⣿⣷⢶⣾⠟⢉⣴⣿⣿⣿⣿⠟⠀⣾⣿⣿⣿⣿⣿⣿⣿
⣿⢏⣶⡮⠵⣿⡹⢟⢱⣎⡇⠀⠻⣿⣿⣯⣭⡀⠀⠘⠁⠈⣿⣿⣿⣿⣿⣿
⡏⣾⡿⠷⠚⠛⠻⢷⣶⢺⣿⡆⣦⡙⢿⣿⣿⣿⣷⣶⣤⣤⡈⢉⣽⣿⣿⣿
⣿⣄⣴⢖⠐⠀⠀⡀⣴⣿⠋⣠⣿⣿⠀⢹⣿⣿⣿⣿⣿⡿⣷⠸⣿⣿⣿⣿
⢟⢟⠑⠀⠀⠀⢄⡾⣫⣴⡾⡛⠿⠟⣴⣿⠿⣻⣿⡿⢋⣾⣿⣧⡙⢿⣿⣿
⡎⣃⠀⠀⢀⢢⡞⣼⣿⣿⡬⡢⡂⢁⣀⠒⠛⠉⠁⠴⢿⣿⠿⠟⠃⠀⠙⢿
⣿⣮⣕⡢⠵⣛⣼⣿⣿⣿⣷⣮⣶⣿⣿⣿⣶⣦⣤⣀⣀⠀⠀⠀⠀⢀⣠⣴",
    "⣿⣿⣿⣿⣿⣿⢿⣿⣿⣿⣿⣿⣿⣿⠟⠙⢿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⢟⣵⡇⢟⡍⣿⣿⣿⣿⠋⠀⠀⠀⠙⢿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⡿⣫⣵⣶⣾⣦⣭⡃⣫⡵⠹⣃⣠⣤⡶⢶⣤⣄⠈⠙⠻⣿⣿⣿⣿⣿⣿
⡟⢱⣿⠛⠉⣙⢿⣿⣿⡼⠃⠀⠀⠙⠻⣿⡷⣮⣻⡆⠀⠀⠈⠛⠛⠿⠿⢿
⡇⣿⣧⡀⠀⠉⣠⣿⣿⠇⠀⠀⠀⠀⣐⠎⣬⣜⢿⠾⢯⡻⣶⡀⠀⠀⠀⣼
⣷⡘⢿⣿⣶⣾⣿⠿⠃⠀⠐⢿⣮⣣⣮⣾⣷⣿⡷⣌⣼⣷⢹⣧⠀⠀⣼⣿
⣿⠃⠀⠈⠉⠁⠀⠀⠀⠀⠀⢸⣿⣿⣿⣿⣿⣿⣿⣎⢿⣿⣿⡟⢀⣼⣿⣿
⣿⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⣼⣿⣿⣿⣿⣿⣿⣿⣿⡌⢻⡿⢡⣈⢻⣿⣿
⣿⡀⠀⠀⠀⠀⠀⠀⠀⣀⢰⣿⣿⣿⣿⣿⣿⣿⣿⣿⡇⠀⠄⠳⠄⣿⣿⣿
⣿⡇⠀⠀⢀⣠⣴⣬⡻⡟⠘⣛⢻⣿⣿⣿⣿⣿⣿⣿⠁⠀⠀⠀⢠⣿⣿⣿
⣿⣿⢠⣾⣿⠿⠛⠿⣿⣶⢿⠋⠀⠛⠿⢿⣿⣿⡿⠏⣠⣤⣶⣾⣿⣿⣿⣿
⣿⡇⣿⣿⣏⠀⠘⠃⣹⣿⣧⢲⠶⠂⠀⠀⠀⠀⠀⣰⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣧⢻⣿⣿⣶⣤⣶⣿⠿⠃⠀⠀⠀⠀⣀⣠⣴⣾⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣷⣭⣛⣛⣛⣋⣥⣤⣤⣶⣶⣾⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿",
    "⢰⣶⡹⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⠿⣛⣭⣶⣶⡆
⠧⠻⣷⡹⣿⣿⣿⣿⣿⣿⣿⣿⣿⠿⠿⠿⣿⣿⠿⣛⣭⣶⣿⣿⡿⢟⣫⣵
⡸⣷⡝⣷⡹⡏⢭⣝⡻⠟⢛⣭⡶⠿⣛⡵⣫⠖⣫⣾⣿⣟⣫⣥⣶⣶⡮⣻
⢫⣌⡻⡏⣧⢻⡄⠙⠻⡆⠭⣔⡲⠶⠭⢱⠇⠰⢟⣭⣿⠿⣛⣋⡩⣭⣾⣿
⣮⢝⡻⣿⣜⠗⣀⣤⠾⣰⣬⣬⢢⣾⡟⡼⠀⠴⣻⣿⣿⠿⠿⠿⠿⣪⣿⣿
⣷⣝⢛⣿⣍⠢⡄⠀⢠⣭⢉⣶⣿⡿⣱⡇⢠⣾⣿⣿⢿⣿⣶⡝⣿⣿⣿⣿
⣿⣧⡛⡽⠟⠂⢄⣺⣿⣿⣜⡛⢟⣵⢟⣀⣤⣾⡿⢿⣷⣌⢭⣥⣿⣿⣿⣿
⣿⣿⣿⡆⢃⣼⣿⣿⠏⣿⣟⣵⣿⣿⣿⣿⣟⢿⣿⡆⣙⣛⠀⠈⡉⠻⣿⣿
⡿⣫⣝⢧⠸⣿⡿⢋⣴⣿⣿⣿⣿⡏⢿⣮⢛⣃⣭⣥⣿⣿⣿⣮⢻⣦⠘⣿
⢱⣿⣿⣷⡄⠈⠃⢈⣫⣭⣭⣭⣉⡀⠀⣴⣾⣿⣿⣿⣿⣿⣿⣿⡇⡟⣷⠸
⡘⣿⣿⣿⣿⣶⣬⣛⣛⣫⣭⣭⣭⣛⣛⠶⢭⡻⢿⣿⣿⣿⣿⣿⢃⡇⡇⡇
⣷⣌⣉⠙⠛⠛⢋⣉⣭⣭⣭⣭⣉⣙⡛⠻⠷⣮⣕⡪⢭⣛⣫⡥⠾⣸⠁⢠
⣿⣿⣿⡿⣱⣾⣿⣿⣿⢟⣫⣭⣭⣝⣛⠿⣶⣤⣉⠙⠳⠦⠤⠴⠚⠁⣠⣿
⣿⣿⣿⠱⠿⢟⣛⣫⣶⣿⣿⣿⣿⣿⣿⣿⣶⣮⣭⣙⣛⣛⣫⣭⣴⣾⣿⣿",
    "⣿⣿⣿⣿⣿⣿⣿⣿⣿⢫⢻⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣇⢮⡻⡟⣝⢇⣿⢸⣿⣿⣿⣿⡿⡫⣢⣿⣿⣿⣿⣿⣿⣿⠿⢿⣿
⣿⣿⣿⣿⡜⣿⣦⡜⣮⢻⢸⣿⣿⡿⣫⡞⣼⣿⣿⣿⣿⠿⣛⣭⡶⣫⣾⣿
⣿⣿⣿⡉⠛⠸⡿⣛⠜⣷⡸⡿⣫⣾⠟⠼⢟⣛⣫⣭⣶⣿⡿⣫⣾⣿⣿⣿
⣿⣿⣔⢶⣤⣤⡀⡙⢷⡹⣏⣾⠿⢟⣚⣭⡵⢖⣢⣾⡿⠋⠚⠉⣉⣭⣿⣿
⣿⣿⣿⣷⣝⢿⣿⣦⠀⢑⠟⢥⢀⣿⣯⣕⠾⣿⣿⣋⣀⣀⣒⣛⣛⡻⢿⣿
⣿⣿⣿⣯⡁⠀⣙⣧⢠⣿⠗⠐⣛⠦⡨⣭⣛⣊⣻⡿⠿⠛⠋⠭⠒⢚⣻⣿
⣿⣿⡋⣕⢾⡿⠿⢣⡿⠃⡀⣰⣿⣿⡲⣿⣿⣿⣶⣶⣦⣤⣄⣐⣚⡻⢿⣿
⣿⣿⣿⣎⢧⢺⢡⢟⡵⣸⢱⡱⡝⣿⢱⠈⠻⣿⣿⡍⠉⠉⣡⣶⣶⣾⣿⣿
⣕⡪⢝⡻⢮⢣⢫⡾⣁⠃⠙⢷⠱⡙⡼⢸⣷⣌⠻⣿⡰⣤⣈⣻⣿⣿⣿⣿
⣿⣿⣷⣮⣓⢧⡧⢞⣵⡶⡪⣸⣦⢳⠃⡻⣿⣿⣷⣌⠃⢻⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣧⢳⠸⣫⠞⢡⠇⢏⡞⢤⠙⣎⢿⣿⣿⣷⣼⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣏⠎⣪⣕⢄⢎⢀⢋⢀⢈⢎⢎⢎⢿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣏⢎⣾⣜⣜⣼⣼⣎⢎⣷⣾⣿⣿⣿⣿⣿⣿⣿⣿⣿",
    "⣿⣿⢿⣿⣿⣿⢫⢫⣶⣽⢟⣫⣭⡻⣿⡿⢟⣛⢿⣿⣿⣫⣦⡈⠙⠻⣿⣿
⣿⣿⣷⣌⢿⣧⢻⣮⡻⣏⣶⡶⣹⢸⣰⣾⣿⣿⣷⣮⣝⣛⣛⣫⡀⠀⢸⣿
⣿⣿⢋⠉⢿⣿⣷⣝⣛⡲⣭⡸⣣⣿⢟⣫⠶⠿⠛⠛⡻⢿⣿⡿⢃⣠⢾⣿
⡿⢱⣿⡄⣠⠈⠛⠛⢿⣿⣎⠁⠻⡱⣋⠲⠭⠳⠄⠀⠀⠁⠪⣤⣀⢽⣿⣿
⡜⣿⣿⢱⣇⠀⡸⠀⠈⠙⢿⠄⠀⠀⠀⠀⢀⠀⠀⡀⠠⡠⡀⢌⢡⢆⣿⣿
⡇⣿⡟⣼⡿⣸⣷⡄⡔⠀⠀⠀⠀⣀⣀⡀⠈⠳⣔⢼⣮⣻⣎⣾⣿⠈⠋⣻
⢱⣿⡇⣿⡇⣿⣿⣸⣿⢠⡇⠀⣾⣿⣿⣿⣷⡄⠘⠮⣿⣷⠝⢳⡝⠆⠐⣿
⣇⢿⣿⣾⣿⣿⣿⣿⣿⣿⣿⡶⠝⣿⣿⣿⣿⡷⠀⠀⠈⢥⣀⣄⠁⠀⠀⢹
⣿⡜⣿⣿⣿⣿⣿⣿⣿⣿⣿⠋⠀⣾⣿⣿⣷⠀⠀⠀⢖⣛⡻⢿⣅⡀⢠⣿
⣯⡳⣹⣿⣿⣿⣿⣿⣿⡝⢏⣤⡀⠻⣿⣿⣿⠆⢠⣾⡟⠛⢻⣧⠁⠀⣨⣿
⣿⣿⣮⣝⠿⣿⣿⣿⠟⢱⣿⣿⣧⠀⢶⣶⣶⣷⣄⠻⣿⣮⠘⠁⣰⣿⣿⣿
⣿⡻⢙⣝⣭⡮⣡⣶⣣⣿⣿⣿⢔⢀⢬⡡⠮⡻⣿⡆⡄⣍⠀⢰⡹⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣧⣣⣿⣧⡳⣹⣾⣿⣿⣾⣿⣿⣦⡙⢎⢿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣦⡁⢹",
    "⣿⣿⣿⣿⣿⣿⣿⡿⣟⣯⣭⢟⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⡿⣟⣯⢬⣽⣛⢵⣿⣿⢿⣛⡻⣿⣿⣿⣿
⣿⣿⣿⡿⣠⣿⣷⣾⠟⣿⡷⣫⣾⣿⣟⣾⣿⣿⣿⣿
⣿⣿⢳⣿⣿⣿⣿⣧⣀⣡⡷⢙⢷⣯⡚⣿⣿⣿⣿⣿
⣿⣿⣯⣟⡿⠿⠿⣛⣵⡟⣵⣿⣷⣝⣷⣿⣿⣿⣿⣿
⣿⣿⣿⣿⡿⣣⣾⣿⣿⠸⣟⣯⣟⡿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⡟⣼⣿⣿⣿⢇⣾⣿⣿⣿⣿⣯⢿⡇⠹⣿⣿
⣿⣿⣿⢹⣿⣿⣿⣿⡼⣿⣿⣿⡏⣿⣿⡧⡀⣰⣿⣿
⣿⣿⣿⣯⢿⣿⣿⣿⣿⣿⣿⣿⠻⣿⣿⣯⢲⣿⣿⣿
⣿⣿⣿⣿⣷⣝⣿⠿⢿⣟⣿⣾⣿⣾⣽⣾⣿⣿⣿⣿",
    "⣿⡿⡻⣿⣿⣿⣿⣿⡿⣛⢿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⡇⣽⠘⠿⢿⣿⢫⣾⠟⣼⣿⣿⢟⣫⣭⣶⣶⣶⣮⣝⢿⣿⣿
⣿⢃⡵⠿⣷⣆⠀⣿⡶⠟⣼⢟⣵⣿⣿⣿⣿⣿⣿⣿⣿⣷⡹⣿
⡇⠺⣜⠿⣸⡟⡃⠹⣿⢣⢣⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣧⢻
⣿⢠⣿⣿⡏⠊⠁⢀⢰⢣⣿⣿⣿⡿⢟⣫⣭⢻⣿⣿⣿⣿⣿⢸
⣇⢿⣿⣿⣿⠖⠀⠚⠳⣄⡉⠉⠁⢠⣿⣿⡏⣾⣿⣿⣿⣿⡿⣸
⣿⣷⣭⣭⣵⠰⠆⠀⠀⢸⣿⣷⣦⣭⣛⣭⣾⣿⣿⣿⣿⡿⢡⣿
⣿⣿⣿⣿⣿⣷⣤⡄⠐⠿⣿⣿⣿⣿⣿⣿⣿⣿⣿⠿⢋⣴⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣷⡀⡀⠀⠉⠛⡛⠛⠛⢋⣉⣤⣶⣿⣿⡿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣷⣝⠦⣄⣀⠘⠿⣿⣿⣿⡿⠿⡿⡛⢁⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣷⣦⣍⣓⡀⠀⠉⠋⠀⠛⠀⣤⣾⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣦⣤⣾⣿⣿⣿",
    "⣿⢟⢿⣿⣿⢟⡛⠿⣛⢿⣿⣿⣿⣿⣿⣿⠿⠿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⢸⢸⣿⢱⠛⢩⠊⡔⣿⣿⣿⣿⣿⡿⣣⡿⠿⣮⡻⣿⣿⣿⢟⢿⣿⣿⣿
⣿⣧⢣⠩⣶⡆⡏⣀⠙⡜⣿⣿⣿⡿⣱⠟⢠⠘⡌⠻⣮⡻⣿⢸⣎⢿⣿⣿
⣿⡏⣦⣵⣿⣿⣾⢟⡃⡀⢹⣿⢟⠕⠁⠀⡎⠀⢣⠀⠈⠻⣜⢸⣿⡜⣿⣿
⣿⣧⠩⠻⢿⣿⠋⠠⢃⡇⠀⠁⠀⠀⠀⢸⢀⣠⣬⣶⣶⣶⡆⣾⣿⣷⢹⣿
⣿⣿⣷⡄⣽⣿⣿⣿⡹⠀⠀⠀⢠⣤⣤⣑⡛⠻⢟⡻⣿⡟⣼⣿⣿⣿⢸⣿
⣿⣿⣿⣿⡜⠽⠷⠛⣡⣶⣤⠀⠀⠉⠻⣿⣿⣷⡄⢐⢨⣾⣿⣿⣿⠏⣾⣿
⡿⡛⣫⣥⠄⠀⢀⣴⣿⣿⣿⣷⣄⠀⠀⠀⣉⡉⠀⠁⠈⠛⠛⠉⠀⢠⣿⣿
⣇⢆⡉⠀⢀⣀⢸⣿⣿⣿⣿⣿⢟⡀⣰⣿⣿⣿⣷⣄⠀⠀⠀⠀⢀⣾⣿⣿
⣿⣷⣾⣿⣿⣿⠘⣛⣛⣫⣭⠶⣛⡅⢿⣿⣿⣿⣿⣿⠀⠀⠀⢀⣾⣿⣿⣿
⣿⣿⣿⣿⣿⡇⣄⠐⠶⠶⠶⢟⣫⡶⠈⠛⠿⠿⠛⠁⠀⠀⠴⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣷⡹⣷⠀⠀⠉⠉⠁⠀⠀⠀⠀⠀⣀⢠⣶⣄⠀⠈⢿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣶⣤⣤⣤⣀⠀⠀⠀⢰⣶⣿⣿⣎⠻⠿⢀⣀⠜⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣦⣀⣀⣼⣿⣿⣿⣿⣷⣮⣵⣭⣾⣿⣿⣿",
    "⣿⣿⡏⣶⣝⢿⡿⠿⢿⢏⣶⠎⢻⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⢇⡟⠀⣰⣾⡿⠒⣼⡏⠀⣾⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⢏⣾⣿⣾⣿⣿⣷⣾⣿⡇⠀⠘⠻⢿⣿⣿⣿⣿⣿⣿⠿⣛⣛⠿⣿⣿⣿
⢱⣿⣿⡿⣫⣽⠿⠛⠻⠿⠃⠀⠀⢠⣦⡙⣿⣿⣿⡟⣵⣿⣿⢟⡛⠀⠙⣿
⡄⠏⣿⡱⠋⠁⣾⢆⣴⠄⠀⠀⢰⡷⠹⠟⠘⣿⡿⣸⣿⣿⡇⣿⣿⣆⠀⠸
⣿⢸⣿⣄⣬⡮⢶⠟⢋⠀⠀⠀⠀⠀⢠⣶⡆⣙⢇⢿⣿⣿⣿⠘⣿⣿⠀⠀
⣿⣷⣭⣋⣑⣪⣥⢾⡱⢸⣰⣜⣶⠤⣀⣼⠸⣿⠎⡸⣿⣿⢗⠅⠸⠃⠀⢀
⣿⣿⣿⣿⣿⣿⡏⠎⢠⣴⣍⢡⣤⣀⠈⠁⠐⠹⣆⠁⠟⢝⠕⠁⠀⠀⠀⣼
⣿⣿⣿⣿⣿⡟⠀⢠⣿⣿⡏⡾⠛⠻⣷⡄⢀⣄⠘⠆⠀⢠⠀⠀⠀⢰⣾⣿
⣿⣿⣿⣿⣿⢸⣧⠈⣿⡟⣴⠰⠆⠀⠈⢿⠸⠏⢠⣷⠆⣾⣧⠀⠀⢸⣿⣿
⣿⣿⣿⣿⣿⡸⣿⢰⠖⢡⢻⣧⠀⠀⠀⠀⠀⢠⣿⠇⠀⠛⠁⠀⠀⣾⣿⣿
⣿⣿⣿⣿⣿⡇⣩⡀⠀⣀⡳⣕⡁⠀⢠⠁⣴⣿⠏⠀⡀⠀⠀⢀⣼⣿⣿⣿
⣿⣿⣿⣿⣿⣷⣍⣀⠀⠉⠁⣛⣅⠀⠀⠂⠙⡁⠀⠀⢸⠶⢾⣮⣝⡻⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣧⣛⡘⠛⢛⣉⣀⣤⣤⣴⣶⣷⣾⣆⠛⢀⣉⠛⢋⣼⣿",
    "⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⡿⣫⣵⣶⣭⡻⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣷⣭⣝⣛⡻⣷⢹
⣿⣿⣿⣿⣇⠲⣮⣭⣶⣶⣶⣾⣍⣵⠆⣿⣿⣿⢸⢸
⣿⣿⣿⣿⡟⣴⢟⡻⣿⣿⣿⢟⡻⣿⡔⣿⠿⣣⢏⣾
⣿⣿⣿⣿⣧⢻⣼⡐⢸⣿⡇⢂⣧⣿⢇⣒⣫⣵⣿⣿
⣿⣿⢫⡵⢖⣊⣙⠻⣿⣿⡿⠟⣫⣵⣿⣿⣿⣿⣿⣿
⣿⣇⢿⡜⣿⡿⣛⡋⠀⣀⣴⣶⢮⣝⡻⣿⣿⣿⣿⣿
⣿⣿⣎⢷⠝⠷⠍⢱⣿⣿⣿⢿⣇⢝⣫⣾⣿⣿⣿⣿
⣿⣿⣿⣷⣦⣄⠀⠀⠙⠿⢇⢿⡿⠸⣿⣿⣿⣿⣿⣿
⣿⣿⣟⣉⣀⣀⣀⣀⣴⣾⣿⣧⣘⠿⠶⠭⢝⣿⣿⣿",
];
