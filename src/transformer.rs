
pub fn transform_matrix_rotation(input: (u16, u16), size: u16) -> (u16, u16) {
    let (x, y) = input;
    // 90° clockwise on a grid whose max index is `size`: (x, y) -> (size - y, x)
    (size - 1 - y, x)
}

pub fn transform_matrix_flip_vertical(input: (u16, u16), size: u16) -> (u16, u16) {
    let (x, y) = input;
    (x, size - 1 - y)
}

pub fn transform_matrix_flip_horizontal(input: (u16, u16), size: u16) -> (u16, u16) {
    let (x, y) = input;
    (size - 1 - x, y)
}

const _SIZE: u16 = 3;

#[cfg(test)]
mod tests {
    use super::*;

    
    #[test]
    fn rotate_cw_top_row() {
        assert_eq!(transform_matrix_rotation((0,0), _SIZE), (2, 0));
        assert_eq!(transform_matrix_rotation((1,0), _SIZE), (2, 1));
        assert_eq!(transform_matrix_rotation((2,0), _SIZE), (2, 2));
    }

    #[test]
    fn rotate_cw_middle_row() {
        assert_eq!(transform_matrix_rotation((0,1), _SIZE), (1, 0));
        assert_eq!(transform_matrix_rotation((1,1), _SIZE), (1, 1));
        assert_eq!(transform_matrix_rotation((2,1), _SIZE), (1, 2));
    }

    #[test]
    fn rotate_cw_bottom_row() {
        assert_eq!(transform_matrix_rotation((0,2), _SIZE), (0, 0));
        assert_eq!(transform_matrix_rotation((1,2), _SIZE), (0, 1));
        assert_eq!(transform_matrix_rotation((2,2), _SIZE), (0, 2));
    }

    #[test]
    fn flip_vertical() {
        assert_eq!(transform_matrix_flip_vertical((0,0), _SIZE), (0, 2));
        assert_eq!(transform_matrix_flip_vertical((1,0), _SIZE), (1, 2));
        assert_eq!(transform_matrix_flip_vertical((2,0), _SIZE), (2, 2));

        assert_eq!(transform_matrix_flip_vertical((0,1), _SIZE), (0, 1));
        assert_eq!(transform_matrix_flip_vertical((1,1), _SIZE), (1, 1));
        assert_eq!(transform_matrix_flip_vertical((2,1), _SIZE), (2, 1));
    }

    #[test]
    fn flip_horizontal() {
        assert_eq!(transform_matrix_flip_horizontal((0,0), _SIZE), (2, 0));
        assert_eq!(transform_matrix_flip_horizontal((1,0), _SIZE), (1, 0));
    }
}