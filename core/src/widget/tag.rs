use super::*;
use crate::UiRsc;
use std::marker::Unsize;

pub struct WidgetTag;
impl<Rsc: UiRsc, W: Widget> WidgetLike<Rsc, WidgetTag> for W {
    type Widget = W;
    fn add(self, rsc: &mut Rsc) -> WeakWidget<W> {
        let w = rsc.ui_mut().widgets.add_weak(self);
        rsc.on_add(w);
        w
    }
}

pub struct FnTag;
impl<Rsc: UiRsc, W: Widget, F: FnOnce(&mut Rsc) -> W> WidgetLike<Rsc, FnTag> for F {
    type Widget = W;
    fn add(self, rsc: &mut Rsc) -> WeakWidget<W> {
        self(rsc).add(rsc)
    }
}

pub trait WidgetFnTrait<Rsc> {
    type Widget: Widget;
    fn run(self, rsc: &mut Rsc) -> Self::Widget;
}
pub struct FnTraitTag;
impl<Rsc: UiRsc, T: WidgetFnTrait<Rsc>> WidgetLike<Rsc, FnTraitTag> for T {
    type Widget = T::Widget;
    #[track_caller]
    fn add(self, rsc: &mut Rsc) -> WeakWidget<T::Widget> {
        self.run(rsc).add(rsc)
    }
}

pub struct RefTag;
impl<Rsc: UiRsc, W: ?Sized + Widget + Unsize<dyn Widget>> WidgetLike<Rsc, RefTag>
    for WeakWidget<W>
{
    type Widget = W;
    fn add(self, _: &mut Rsc) -> WeakWidget<W> {
        self
    }
}

pub struct RefFnTag;
impl<Rsc: UiRsc, W: ?Sized + Widget + Unsize<dyn Widget>, F: FnOnce(&mut Rsc) -> WeakWidget<W>>
    WidgetLike<Rsc, RefFnTag> for F
{
    type Widget = W;
    fn add(self, rsc: &mut Rsc) -> WeakWidget<W> {
        self(rsc)
    }
}

pub struct ViewTag;
impl<Rsc: UiRsc, V: WidgetView> WidgetLike<Rsc, ViewTag> for V {
    type Widget = V::Widget;
    fn add(self, _: &mut Rsc) -> WeakWidget<Self::Widget> {
        self.root()
    }
}

pub struct ArrTag;
