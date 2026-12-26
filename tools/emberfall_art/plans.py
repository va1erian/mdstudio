"""The plans of the areas, one letter for each cell of 16 pixels.

    .  grass          *  flowers        i  high grass     -  path
    :  sand           ~  water          T  trunk          Y  crown of a tree
    ^  mountain       n  hills          =  bridge         V  village
    O  cave mouth     >  stairs         s  sign           W  wood
    [R] roof          p  plaster        Q  window         D  door
    F  fence          w  well           u  brazier        C  crate
    c  counter        b  bed            _  floor          #  wall
    t  carpet         l  barrel         ,  cave floor     %  cave wall
    @  nothing        A  altar          X  crystal, and x above it

One can stand behind the uppermost pixels of a thing, but not in it, so what is
higher than its own cell closes the cells above it as well.
"""

import numpy as np


def layout(text):
    """The cells of a plan as an array."""
    return np.array([list(row) for row in text.strip("\n").split("\n")])


VILLAGE = layout(
    """
YYYYYYYYYYYYYYYYYYYYYYYYYYYY
TY[RRRRR]TYYTYYTYYTY[RRRRR]Y
YY[RRRRR]..*......*.[RRRRR]T
YT[RRRRR]...........[RRRRR]Y
TYpppppppFF..*..*...pppppppT
YYppppppp...........pppppppY
YTpQpDpQp...-----...pQpDpQpT
TY.*.-------------------.*YY
YY....---.---uu----------.YT
YT.*......---uu----..---..TY
TY.~~~~...--------..*....*YT
YY~~~~~~*..------ww.*.iiiiTY
YT~~~~~~..*.---..ww...iiiiYT
TY.~~~~[RRRRR]-.*...[RRRRR]Y
YY..*..[RRRRR]-.....[RRRRR]T
YT.....[RRRRR]-...*.[RRRRR]Y
TY.*...ppppppp-.....pppppppT
YY.FFFFppppppp-..*..pppppppY
YT.....pQpDpQpC-.*..pQpDpQpT
TY.*.*...----------------.YY
YY.FFFF..*.*..---..*.....*YT
YYYYYYYYYYYYY.s--.YYYYYYYYYY
YTYYTYYTYYTYYY.--YYTYYTYYTYY
TYYTYYTYYTYYTY.--YTYYTYYTYYT
"""
)

HOUSE = layout(
    """
##############
##############
##############
#bb________ll#
#bb_________l#
#____________#
#__cccccccc__#
#____________#
#l___tttt____#
#____tttt___l#
#____tttt____#
######__######
"""
)
