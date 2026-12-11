use serde::{Deserialize, Serialize};

pub const TITLEBAR_HEIGHT_PX: u32 = 40;
pub const TOOLBAR_HEIGHT_PX: u32 = 44;
pub const BOOKMARKS_BAR_HEIGHT_PX: u32 = 32;
pub const VERTICAL_RAIL_EXPANDED_PX: u32 = 224;
pub const VERTICAL_RAIL_COLLAPSED_PX: u32 = 56;
pub const SIDE_PANEL_WIDTH_PX: u32 = 320;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct LayoutRect {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct BrowserLayoutRects {
    pub chrome_bar: LayoutRect,
    pub vertical_rail: Option<LayoutRect>,
    pub side_panel: Option<LayoutRect>,
    pub primary_viewport: LayoutRect,
    pub secondary_viewport: Option<LayoutRect>,
}

impl BrowserLayoutRects {
    pub fn compute(
        window_width: u32,
        window_height: u32,
        vertical_tabs: bool,
        vertical_collapsed: bool,
        split_active: bool,
        show_bookmarks_bar: bool,
        side_panel_open: bool,
    ) -> Self {
        let chrome_h = TITLEBAR_HEIGHT_PX
            + TOOLBAR_HEIGHT_PX
            + if show_bookmarks_bar {
                BOOKMARKS_BAR_HEIGHT_PX
            } else {
                0
            };

        let safe_w = window_width.max(360);
        let safe_h = window_height.max(chrome_h + 120);
        let content_h = safe_h.saturating_sub(chrome_h);

        let chrome_bar = LayoutRect {
            x: 0,
            y: 0,
            width: safe_w,
            height: chrome_h,
        };

        let (rail_w, vertical_rail) = if vertical_tabs {
            let w = if vertical_collapsed {
                VERTICAL_RAIL_COLLAPSED_PX
            } else {
                VERTICAL_RAIL_EXPANDED_PX
            };
            (
                w,
                Some(LayoutRect {
                    x: 0,
                    y: chrome_h,
                    width: w,
                    height: content_h,
                }),
            )
        } else {
            (0, None)
        };

        let panel_w = if side_panel_open && safe_w.saturating_sub(rail_w) >= 560 {
            SIDE_PANEL_WIDTH_PX
        } else {
            0
        };

        let content_x = rail_w;
        let content_w = safe_w.saturating_sub(rail_w + panel_w);

        let side_panel = if panel_w > 0 {
            Some(LayoutRect {
                x: content_x + content_w,
                y: chrome_h,
                width: panel_w,
                height: content_h,
            })
        } else {
            None
        };

        if split_active && content_w >= 480 {
            let left_w = content_w / 2;
            let right_w = content_w.saturating_sub(left_w);
            Self {
                chrome_bar,
                vertical_rail,
                side_panel,
                primary_viewport: LayoutRect {
                    x: content_x,
                    y: chrome_h,
                    width: left_w,
                    height: content_h,
                },
                secondary_viewport: Some(LayoutRect {
                    x: content_x + left_w,
                    y: chrome_h,
                    width: right_w,
                    height: content_h,
                }),
            }
        } else {
            Self {
                chrome_bar,
                vertical_rail,
                side_panel,
                primary_viewport: LayoutRect {
                    x: content_x,
                    y: chrome_h,
                    width: content_w,
                    height: content_h,
                },
                secondary_viewport: None,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_bookmarks_bar_side_panel_and_split_layouts() {
        let with_bm = BrowserLayoutRects::compute(1280, 820, false, false, false, true, false);
        assert_eq!(with_bm.chrome_bar.height, 116);
        assert_eq!(with_bm.primary_viewport.y, 116);
        assert_eq!(with_bm.primary_viewport.height, 704);
        assert!(with_bm.side_panel.is_none());

        let with_panel = BrowserLayoutRects::compute(1280, 820, false, false, false, true, true);
        assert_eq!(with_panel.primary_viewport.width, 960);
        assert_eq!(with_panel.side_panel.unwrap().x, 960);
        assert_eq!(with_panel.side_panel.unwrap().width, 320);

        let split = BrowserLayoutRects::compute(1280, 820, true, false, true, false, false);
        assert_eq!(split.chrome_bar.height, 84);
        assert_eq!(split.vertical_rail.unwrap().width, 224);
        assert_eq!(split.primary_viewport.width, 528);
        assert_eq!(split.secondary_viewport.unwrap().width, 528);
    }
}
