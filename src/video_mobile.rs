//! Android's flexible YUV420 images can have padded rows, interleaved chroma,
//! or a crop inside a larger decoder allocation. Validate before reading.
pub fn convert<T>(layout: [i32; 10], planes: [&[u8]; 3], mut pixel: impl FnMut(u8, u8, u8) -> T) -> Option<([usize; 2], Vec<T>)> {
    let [w, h, left, top, ys, us, vs, yp, up, vp] = layout.map(|v| v as usize);
    if layout.iter().any(|&n| n < 0) || !(1..=4096).contains(&w) || !(1..=4096).contains(&h)
        || left > 4096 || top > 4096 || left % 2 != 0 || top % 2 != 0 || yp != 1
        || !(1..=2).contains(&up) || !(1..=2).contains(&vp) {
        return None;
    }
    let [y, u, v] = planes;
    let fits = |plane: &[u8], stride, step, scale| {
        let last = (left + w - 1) / scale * step;
        last < stride && (top + h - 1) / scale * stride + last < plane.len()
    };
    if !fits(y, ys, yp, 1) || !fits(u, us, up, 2) || !fits(v, vs, vp, 2) { return None; }
    let mut out = Vec::with_capacity(w * h);
    for row in top..top + h {
        let y0 = row * ys + left;
        let u0 = row / 2 * us + left / 2 * up;
        let v0 = row / 2 * vs + left / 2 * vp;
        let luma = &y[y0..y0 + w];
        let (u, v) = (&u[u0..], &v[v0..]);
        for (col, pair) in luma.chunks(2).enumerate() {
            let (a, b) = (u[col * up], v[col * vp]);
            for &lum in pair {
                out.push(pixel(lum, a, b));
            }
        }
    }
    Some(([w, h], out))
}

/// Keep at most about 20 MiB of decoded frames at 720p/1080p.
pub fn ready(w: u32, h: u32) -> usize {
    let bytes = (w as usize).saturating_mul(h as usize).saturating_mul(4);
    ((20 * 1024 * 1024) / bytes.max(1)).clamp(2, 8)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn padded_planar_and_interleaved_match_with_crop() {
        let y: Vec<u8> = (0..32).collect();
        let u = [0,0,0,0,0,1,2];
        let v = [0,0,0,0,0,3,4];
        let uv = [0,0,0,0,0,0,0,0,0,0,1,3,2,4];
        let rgb = |y,u,v| [y,u,v];
        let a = convert([3,2,2,2,8,4,4,1,1,1], [&y,&u,&v],rgb).unwrap();
        let b = convert([3,2,2,2,8,8,8,1,2,2], [&y,&uv,&uv[1..]],rgb).unwrap();
        assert_eq!(a,b);
        assert_eq!(a.1, [[18,1,3],[19,1,3],[20,2,4],[26,1,3],[27,1,3],[28,2,4]]);
    }

    #[test]
    fn reject_short_buffers_and_invalid_layout() {
        let p: [&[u8];3] = [&[0;4], &[0], &[0]];
        for size in [0, -1, 3, i32::MAX] {
            assert!(convert([size,2,0,0,2,1,1,1,1,1],p,|_,_,_| ()).is_none());
        }
        assert!(convert([2,2,0,0,2,1,1,1,1,1], [&[0;3],p[1],p[2]],|_,_,_| ()).is_none());
    }

    #[test]
    fn bound_ready_queue() {
        assert_eq!(ready(1280,720),5);
        assert_eq!(ready(1920,1080),2);
        assert_eq!(ready(640,360),8);
    }
}
