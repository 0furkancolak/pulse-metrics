use super::*;

const WIDTHS: [Columns; 3] = [Columns::Narrow, Columns::Medium, Columns::Wide];

impl Placement {
    fn covers(&self, column: usize, row: usize) -> bool {
        (self.column..self.column + self.width).contains(&column)
            && (self.row..self.row + self.height).contains(&row)
    }
}

/// How many cells no tile covers.
fn count_holes(placed: &[Placement], columns: usize) -> usize {
    let cells = (0..row_count(placed)).flat_map(|row| (0..columns).map(move |column| (column, row)));
    cells.filter(|(column, row)| !placed.iter().any(|placement| placement.covers(*column, *row))).count()
}

fn without(missing: &[Tile]) -> Vec<Tile> {
    Tile::ALL.into_iter().filter(|tile| !missing.contains(tile)).collect()
}

#[test]
fn a_wider_window_shows_more_columns() {
    assert_eq!(Columns::for_width(340.0), Columns::Narrow);
    assert_eq!(Columns::for_width(619.0), Columns::Narrow);
    assert_eq!(Columns::for_width(700.0), Columns::Medium);
    assert_eq!(Columns::for_width(1200.0), Columns::Wide);
}

#[test]
fn the_default_board_fills_whole_rows_on_every_machine() {
    for columns in WIDTHS {
        for missing in [&[][..], &[Tile::Battery], &[Tile::Temperature], &[Tile::Battery, Tile::Temperature]]
        {
            let placed = arrange(&without(missing), columns);
            assert_eq!(
                count_holes(&placed, columns.count()),
                0,
                "{columns:?} without {missing:?}: {placed:#?}"
            );
        }
    }
}

#[test]
fn tiles_never_overlap_or_leave_the_board() {
    let mut order = Tile::ALL.to_vec();
    for columns in WIDTHS {
        for shift in 0..order.len() {
            order.rotate_left(shift);
            let placed = arrange(&order[..order.len() - shift], columns);
            for (index, placement) in placed.iter().enumerate() {
                assert!(placement.column + placement.width <= columns.count());
                assert!(placed[index + 1..].iter().all(|other| !other.overlaps(placement)), "{placed:#?}");
            }
        }
    }
}

#[test]
fn one_tile_takes_the_whole_width_and_none_is_fine() {
    assert_eq!(arrange(&[Tile::Load], Columns::Wide)[0].width, 6);
    assert!(arrange(&[], Columns::Wide).is_empty());
}

#[test]
fn tiles_can_be_hidden_and_moved() {
    let mut board = Board::default();
    board.hide(Tile::Memory);
    board.hide(Tile::Memory);
    assert_eq!(board.hidden(), [Tile::Memory]);
    board.move_later(Tile::Cpu);
    assert_eq!(board.shown()[..2], [Tile::Load, Tile::Cpu]);
    board.move_earlier(Tile::Load);
    assert_eq!(board.shown()[0], Tile::Load);
    board.move_to(Tile::Battery, Tile::Load);
    assert_eq!(board.shown()[0], Tile::Battery);
    board.show(Tile::Memory);
    assert_eq!(board.shown().len(), Tile::ALL.len());
}

#[test]
fn an_incomplete_order_is_completed() {
    let board = Board::new([Tile::Network, Tile::Network, Tile::Cpu], []);
    assert_eq!(board.order()[..3], [Tile::Network, Tile::Cpu, Tile::Memory]);
    assert_eq!(board.order().len(), Tile::ALL.len());
}

#[test]
fn every_tile_can_be_found_by_its_key() {
    for tile in Tile::ALL {
        assert_eq!(Tile::from_key(tile.key()), Some(tile));
    }
}
