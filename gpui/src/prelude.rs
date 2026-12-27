//! What most views need: `use tilework_gpui::prelude::*;` beside `use gpui_kit::*;`.
//!
//! It has the components, the theme, the modules `kit` and [`tokens`], the trait for tooltips and gpui's own prelude.

pub use gpui_kit::prelude::*;

pub use crate::kit::{self, Tip};
pub use crate::{
    Accordion, ActionBar, Avatar, Badge, Banner, Board, BoardCard, Breadcrumbs, Button, Checkbox, Choice, Choices,
    Colors, Command, CommandPalette, Divider, DocTab, DocTabs, Field, FilePicker, Filter, FilterBar, GroupHeader,
    IconButton, Lane, Link, Modal, Moment, PageLayout, Pagination, Progress, Prop, SearchMenu, Selection, SideItem,
    Sidebar, Skeleton, Spinner, Switch, Tag, Theme, Timeline, Toast, Toasts, Tone, tokens,
};
