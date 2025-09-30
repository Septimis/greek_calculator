const COL_COUNT : usize = 12;
const ROW_COUNT : usize = 4;
const LAYER_COUNT : usize = 5;
const TARGET_NUMBER : u8 = 42;

const PUZZLE : [[[Option<u8>; COL_COUNT]; ROW_COUNT]; LAYER_COUNT] =
[
    // Layer 0 (Bottom)
    [
    /*    Columns proceed from Left -> Right starting at an arbitrary spot                                                       */
    /*    Col 0     Col 1     Col 2     Col 3     Col 4     Col 5     Col 6     Col 7     Col 8     Col 9     Col 10    Col 11   */
        [ Some(08), Some(03), Some(04), Some(12), Some(02), Some(05), Some(10), Some(07), Some(16), Some(08), Some(07), Some(08) ], // Row 0 (Outer)
        [ Some(04), Some(04), Some(06), Some(06), Some(03), Some(03), Some(14), Some(14), Some(21), Some(21), Some(09), Some(09) ], // Row 1
        [ Some(04), Some(05), Some(06), Some(07), Some(08), Some(09), Some(10), Some(11), Some(12), Some(13), Some(14), Some(15) ], // Row 2
        [ Some(11), Some(11), Some(14), Some(11), Some(14), Some(11), Some(14), Some(14), Some(11), Some(14), Some(11), Some(14) ], // Row 3 (Inner)
    ],

    // Layer 1
    [
        [ Some(12), None,     Some(06), None,     Some(10), None,     Some(10), None,     Some(01), None,     Some(09), None     ],
        [ Some(02), Some(13), Some(09), None,     Some(17), Some(19), Some(03), Some(12), Some(03), Some(26), Some(06), None     ],
        [ Some(06), None,     Some(14), Some(12), Some(03), Some(08), Some(09), None,     Some(09), Some(20), Some(12), Some(03) ],
        [ Some(07), Some(14), Some(11), None,     Some(08), None,     Some(16), Some(02), Some(07), None,     Some(09), None	 ],
    ],

    // Layer 2
    [
        [ None,     None,     None,     None,     None,     None,     None,     None,     None,     None,     None,     None     ],
        [ Some(22), None,     Some(16), None,     Some(09), None,     Some(05), None,     Some(10), None,     Some(08), None     ],
        [ Some(11), Some(26), Some(14), Some(01), Some(12), None,     Some(21), Some(06), Some(15), Some(04), Some(09), Some(18) ],
        [ Some(17), Some(04), Some(05), None,     Some(07), Some(08), Some(09), Some(13), Some(09), Some(07), Some(13), Some(21) ],
    ],

    // Layer 3
    [
        [ None,     None,     None,     None,     None,     None,     None,     None,     None,     None,     None,     None     ],
        [ None,     None,     None,     None,     None,     None,     None,     None,     None,     None,     None,     None     ],
        [ Some(04), None,     Some(07), Some(15), None,     None,     Some(14), None,     Some(09), None,     Some(12), None     ],
        [ Some(07), Some(03), None,     Some(06), None,     Some(11), Some(11), Some(06), Some(11), None,     Some(06), Some(17) ],
    ],

    // Layer 4 (Top)
    [
        [ None,     None,     None,     None,     None,     None,     None,     None,     None,     None,     None,     None     ],
        [ None,     None,     None,     None,     None,     None,     None,     None,     None,     None,     None,     None     ],
        [ None,     None,     None,     None,     None,     None,     None,     None,     None,     None,     None,     None     ],
        [ Some(03), None,     Some(06), None,     Some(10), None,     Some(07), None,     Some(15), None,     Some(08), None     ],
    ],
];

// Each element represents how many times that layer (layer = index) has been rotated counter-clock wise
struct LayerRotation(u8, u8, u8, u8, u8);
impl LayerRotation {
    fn get(&self, index : usize) -> u8 {
        match index {
            0 => self.0,
            1 => self.1,
            2 => self.2,
            3 => self.3,
            4 => self.4,
            _ => panic!("Index out of range on LayerRotation"),
        }
    }
}

/**
 * Provided an x & y coordinate, returns the top-most visible number on the disk
 *
 * @arg x:        The x-coordinate on the disk (left to right)
 * @arg y:        The y-coordinate on the disk (outer to inner)
 * @arg rotation: The current rotational state of the disk (see the LayerRotation struct)
 *
 * return:        The top-most visible number at the specified x,y coordinate
 */
fn get_num_at_xy(x : usize, y : usize, rotation : &LayerRotation) -> u8 {
    let mut layer : usize = LAYER_COUNT - 1;

    loop {
        if PUZZLE[layer][y][(x % COL_COUNT + rotation.get(layer) as usize) % COL_COUNT] == None {
            layer -= 1;
            continue;
        }

        return PUZZLE[layer][y][(x + rotation.get(layer) as usize) % COL_COUNT].unwrap();
    }
}

/**
 * Provided a column index (x-coordinate), returns the sum of that column of the top-most visible numbers on the disk
 *
 * @arg x:        The column index (x-coordinate) that needs to be summed
 * @arg rotation: The current rotational state of the disk (see the LayerRotation struct)
 *
 * @return:       The sum of the specified column of the top-most visible numbers on the disk
 */
fn get_col_sum(x : usize, rotation : &LayerRotation) -> u8 {
    let mut sum : u8 = 0u8;
    let mut y : usize = 0;

    while y < ROW_COUNT {
        sum += get_num_at_xy(x, y, rotation);
        y += 1;
    }

    return sum;
}

// Prints the board and the proof that a solution was found
fn print_solution(rotation : &LayerRotation) {
    println!("\nFound Solution");
    println!("\tRotate layer 0 by {0}\n\tRotate layer 1 by {1}\n\tRotate layer 2 by {2}\n\tRotate layer 3 by {3}\n\tRotate layer 4 by {4}\n",
        rotation.0,
        rotation.1,
        rotation.2,
        rotation.3,
        rotation.4
    );

    println!("PROOF");

    let mut x : usize = 0;
    while x < COL_COUNT {
        print!("\tColumn {0}:", x);
        println!("\t{0} + {1} + {2} + {3} = {4}",
            get_num_at_xy(x, 0, rotation),
            get_num_at_xy(x, 1, rotation),
            get_num_at_xy(x, 2, rotation),
            get_num_at_xy(x, 3, rotation),
            get_col_sum(x, rotation)
        );

        x += 1;
    }
    println!("\n");
}

fn main() {
    let mut puzzle_rotation : LayerRotation = LayerRotation(0, 0, 0, 0, 0);

    puzzle_rotation.1 = 0;
    while (puzzle_rotation.1 as usize) < COL_COUNT 
    {

        puzzle_rotation.2 = 0;
        while (puzzle_rotation.2 as usize) < COL_COUNT
        {

            puzzle_rotation.3 = 0;
            while (puzzle_rotation.3 as usize) < COL_COUNT
            {

                puzzle_rotation.4 = 0;
                'rotate_layer_4_loop:
                while (puzzle_rotation.4 as usize) < COL_COUNT
                {

                    let mut x : usize = 0;
                    while x < COL_COUNT
                    {
                        if get_col_sum(x, &puzzle_rotation) != TARGET_NUMBER
                        {
                            puzzle_rotation.4 += 1;
                            continue 'rotate_layer_4_loop;
                        }

                        x += 1;
                    }

                    print_solution(&puzzle_rotation);
                    puzzle_rotation.4 += 1;
                }

                puzzle_rotation.3 += 1;
            }

            puzzle_rotation.2 += 1;
        }

        puzzle_rotation.1 += 1;
    }
}
