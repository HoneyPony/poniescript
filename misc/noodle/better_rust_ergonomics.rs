#[poni_class]
struct Tilemap {
    inner: macroquad::Tilemap,
}

impl Tilemap {
    #[poni_fn]
    fn get_size(self: Gp<Self>) -> Vec2i {
        let mut size: Vec2i = Vec2i { x: 0, y: 0 };
        for layer in &map.get_inner().inner.layers {
            let layer = layer.1;
            size.x = size.x.max(layer.width as PsInt);
            size.y = size.y.max(layer.height as PsInt);
        }
        size
    }
}
