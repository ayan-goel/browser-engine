/// The original Stillwater drawing as path data on an 820 × 267 pt sheet.
/// Shapes are listed from the sky forward. Colors come from the appearance.
enum StillwaterArt {
    enum Ink { case sky, sun, haze, far, near, lake, shore, pine, glint, sail }

    static let land: [(Ink, String)] = [
        (.haze, """
        M0 90L49 79 84 82 147 56 184 71 201 70 271 96 291 94 370 120 411 117 452 109 496 116 602 \
        111 648 91 694 88 726 76 761 77 820 55V208H0Z
        """),
        (.far, """
        M0 96L74 83 137 105 199 86 239 104 255 100 314 115 361 125 379 133 441 134 480 123 523 \
        131 600 112 624 111 666 98 713 97 750 85 770 88 820 79V215H0Z
        """),
        (.near, """
        M0 95L53 107 83 106 147 130 183 128 224 138 256 142 290 153 397 164 466 154 510 157 538 \
        149 575 143 609 141 649 124 693 128 719 119 758 112 820 89V207H0Z
        """),
        (.lake, """
        M0 167H820V267H0Z
        """),
        (.shore, """
        M0 134l34 3 22 7 68 3 58 9 52 5 49 9 71 3-43 4-115-1-48 5-148-1Z
        """),
        (.shore, """
        M820 123l-33 7-31 16-57 6-39 7-25 8-63 5 40 4 106 2 48 10 54 6Z
        """)
    ]

    static let banks: [(Ink, String)] = [
        (.pine, """
        M0 181l51 3 33 12 45 5 66 12 47 16 51 7-34 4-40 2 70 10 83 15H0Z
        """),
        (.pine, """
        M820 154l-67 31-43 8-18 13-88 23-30 13-75 25h321Z
        """)
    ]

    static let glints = """
    M405 176h172m-130 6h109m-40 6h82m-77 6h51m-86 9h58m-64 12h73m-143 8h64m-94 14h106m-143 \
    11h94 M203 185h104m29 0h63m-118 12h108m-39 9h79m162-20h31m-62 27h59m-311 \
    19h46m-79-15h37m-98-13h25
    """

    static let birds = """
    M308 59q7-1 11 5 4-7 11-8M337 46q5 0 8 4 3-4 8-5M358 65q4 0 7 4 3-5 7-5
    """

    static let hull = "M462 206h34l-6 5h-22z M480 179v24h-13z"
    static let sail = "M482 187v16h10Z"
    static let wake = "M462 215h31 m-37 4h18 m4 0h20"

    /// One spruce, placed by its tip and scaled for distance.
    static let spruce = """
    M0 0L-4 17l2-1-6 13 4-2-8 13 6-2-8 12 5-2-8 12 7-2-10 14 8-2-11 14 9-3-9 12 \
    21-4v15h4V89l19 4-8-11 9 2-12-14 9 3-11-15 7 2-8-12 5 2-8-13 6 3-8-14 4 3-6-14 2 2Z
    """

    static let grove: [(x: Double, y: Double, scale: Double, ink: Ink)] = [
        (2, 24, 1.88, .pine),
        (32, 75, 1.36, .shore),
        (57, 54, 1.58, .pine),
        (86, 113, 1.03, .shore),
        (101, 69, 1.55, .pine),
        (125, 130, 0.88, .pine),
        (147, 142, 0.79, .pine),
        (164, 150, 0.72, .pine),
        (177, 134, 0.96, .pine),
        (203, 161, 0.7, .pine),
        (227, 188, 0.52, .pine),
        (642, 180, 0.49, .pine),
        (663, 153, 0.68, .pine),
        (683, 164, 0.52, .pine),
        (702, 117, 0.96, .pine),
        (721, 148, 0.63, .pine),
        (742, 104, 1.05, .pine),
        (761, 77, 1.26, .pine),
        (786, 95, 1.03, .pine),
        (806, 32, 1.78, .pine),
        (825, 60, 1.42, .pine)
    ]
}
