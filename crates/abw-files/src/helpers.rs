use crate::MapPos;

pub(crate) fn parse_position(key: &str) -> Option<MapPos> {
    let coords: Vec<_> = key.split('x').collect();
    if coords.len() < 2 {
        None
    } else {
        let x: usize = coords[0].parse().unwrap_or_default();
        let y: usize = coords[1].parse().unwrap_or_default();
        if x == 0 || y == 0 {
            None
        } else {
            Some((x - 1, y - 1))
        }
    }
}
