use crate::model::{SegmentState, SegmentStatus};

pub const MAX_CONNECTIONS: usize = 16;
pub const MIN_SEGMENT_SIZE: u64 = 256 * 1024;

pub fn plan_segments(total_bytes: Option<u64>, resumable: bool) -> Vec<SegmentState> {
    match (total_bytes, resumable) {
        (Some(0), _) => vec![SegmentState {
            index: 1,
            start: 0,
            end: 0,
            downloaded: 0,
            status: SegmentStatus::Completed,
            info: "Completed".to_string(),
        }],
        (Some(total), true) => {
            let count = ((total / MIN_SEGMENT_SIZE) as usize).clamp(1, MAX_CONNECTIONS);
            let base_len = total / count as u64;
            let remainder = total % count as u64;
            let mut segments = Vec::with_capacity(count);
            let mut offset = 0u64;
            for idx in 0..count {
                let len = base_len + if (idx as u64) < remainder { 1 } else { 0 };
                let end = offset + len - 1;
                segments.push(SegmentState {
                    index: idx + 1,
                    start: offset,
                    end,
                    downloaded: 0,
                    status: SegmentStatus::Pending,
                    info: "Connecting...".to_string(),
                });
                offset = end + 1;
            }
            segments
        }
        (Some(total), false) => vec![SegmentState {
            index: 1,
            start: 0,
            end: total - 1,
            downloaded: 0,
            status: SegmentStatus::Pending,
            info: "Connecting...".to_string(),
        }],
        (None, _) => vec![SegmentState {
            index: 1,
            start: 0,
            end: u64::MAX,
            downloaded: 0,
            status: SegmentStatus::Pending,
            info: "Connecting...".to_string(),
        }],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_large_resumable_download_without_gaps() {
        let total = 10_485_763u64;
        let segs = plan_segments(Some(total), true);
        assert_eq!(segs.len(), MAX_CONNECTIONS);
        let mut cursor = 0u64;
        for seg in &segs {
            assert_eq!(seg.start, cursor);
            assert!(seg.end >= seg.start);
            cursor = seg.end + 1;
        }
        assert_eq!(cursor, total);
    }

    #[test]
    fn keeps_single_segment_for_small_or_non_resumable() {
        let small = plan_segments(Some(65_536), true);
        assert_eq!(small.len(), 1);
        assert_eq!(small[0].start, 0);
        assert_eq!(small[0].end, 65_535);

        let non_resumable = plan_segments(Some(50_000_000), false);
        assert_eq!(non_resumable.len(), 1);
        assert_eq!(non_resumable[0].start, 0);
        assert_eq!(non_resumable[0].end, 49_999_999);
    }
}
