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
    M  masonry        L  lamp           m  market stall   g  cabbages
    a  anvil
    M  masonry        L  lamp           m  market stall   g  cabbages
    a  anvil
    M  masonry        L  lamp           m  market stall   g  cabbages
    a  anvil
    M  masonry        L  lamp           m  market stall   g  cabbages
    a  anvil
    M  masonry        L  lamp           m  market stall   g  cabbages
    a  anvil
    M  masonry        L  lamp           m  market stall   g  cabbages
    a  anvil
    M  masonry        L  lamp           m  market stall   g  cabbages
    a  anvil
    M  masonry        L  lamp           m  market stall   g  cabbages
    a  anvil
    M  masonry        L  lamp           m  market stall   g  cabbages
    a  anvil
    M  masonry        L  lamp           m  market stall   g  cabbages
    a  anvil
    M  masonry        L  lamp           m  market stall   g  cabbages
    a  anvil
    M  masonry        L  lamp           m  market stall   g  cabbages
    a  anvil
    M  masonry        L  lamp           m  market stall   g  cabbages
    a  anvil
    M  masonry        L  lamp           m  market stall   g  cabbages
    a  anvil

One can stand behind the uppermost pixels of a thing, but not in it, so what is
higher than its own cell closes the cells above it as well.
"""

import numpy as np


def layout(text):
    """The cells of a plan as an array."""
    return np.array([list(row) for row in text.strip("\n").split("\n")])


WORLD = layout(
    """
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
~~~~~:~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
~~~~::::~~~~~~~~~~~~~~~~~~~~~~~~~~:::~~~~~~~~~~~~~~~~~~~~~~~~~~~
~~~:...::~~~:::......::~~~~~~~~~~~:::::::::~~~~~~~~~~~~~~~~~~~~~
~~~:.*..:~~::....*....*:~~~~~~~~~::.......^::::~~~~~~::::~~~~~~~
~~~:.....:::..*........:~~~~~~~~~~~......^^^^.::::::::...::~~~~~
~~~:....*iii....ii.....n::::::::W~~~.....^^^^..nniiinn...n:~~~~~
~~~:WWWiTiWWWWWWWWW....niiWWWWWWW~~~...iW^^^^.......nnnnnn::~~~~
~~~:WWWWWWWWWWWWWWW.u...nnWWWWWWW~~~i..WW^^^WW..*....niin.WW:~~~
~~~~:WWWWWWWWWWWWWW.-.W...iWWWWWW~~~in.iWWWii........niii.WWWW:~
~~~~:WWWWWWWWWWWWWWW-WW...iWWWWWi~~~in.iWW*....^^^.^^^iiWWWWWW:~
~~~~:WWWWWWiiiiiiiWW-WWWWWi..nnni~~iin.WWi....^^^^^^O^iWWWW...:~
~~~~:WWWWWW.*....iWW-WWWWWT..*..~~~ii..iWi....^^^^^.-..WWWi..:~~
~~~~:WWWWWW.......WW-WWWWWW.....~~*....iWW*....^^^^.-..WWW..::~~
~~~~~:WWWWi.........-..WiWWWWW.~~~...*.WWWW...W------..WWW..:~~~
~~~~~:iWWWT.........-.....WWWWW~~......WWWWWWWW-WW..*.^WWW..:~~~
~~~~~:*iWii.*.......-..*..WWWW~~~......WWWWWWWW-WW*..^^^Wi..:~~~
~~~~~:n.*...........-.....WWW~~~**.....iWWWWWWW-WW...^^^i...:~~~
~~~~~:n.*...........-.....WWW~~...*.....n......-.....^^^....:~~~
~~~~~:n..*..*.WWWWni-in....W~~~.....i.........*-......^^.*.W:~~~
~~~~~:n.......WWWWii--------==-----------......-....W......W:~~~
~~~~~:i.......WWWWniii-*...~~~i.*..ii...-......-.*.iW......W:~~~
~~~~~:ii....*.........-....~~~.WWW......-*.....-...iWT......:~~~
~~~~~~:WWWnn....*...i.-....~~~.WWW.nn...-......-..iWWW*......:~~
~~~~~~:WWWiin.V....iWi-....~~~.WWWiiin..--------TiWWWW.......:~~
~~~~~~:WWWiii.-.s..iWi-....~~~*WWWiiii...*.....iiTiWT........:~~
~~~~~~:WWWWin.---------....~~~*WWWiiii.........WWW...........:~~
~~~~::WWWWWWWWWWWWWWWW.s....~~.iWiiiii........iWWW.......*...:~~
~~~:WWWWWWWWWWWWWWWWWW......~~~.Wiiiii........WWWW.........*.:~~
~~~WWWWWWWWWWWWWWWWWWW.......~~..niiii........iWWW......ii...:~~
~~:...WWWWWi......niWi.......~~~*niiii........iWWWi.*.WWWWWWW:~~
~~~..*.iTW.........nnn........~~~niiii.*....i....WWWWWWWWWWWW:~~
~~~:...........................~~.iiin.*....Ti....WWWWWWWWWWW:~~
~~~:....Tiii............nnn....~~~nnn.............WWWWWWWWWW:~~~
~~~::..::~~::..........:::::*...~~..............TiiTi.......:~~~
~~~~:::~~~~~:WWii..*.::~~~~~::::~~::::::::::::::::.....*....:~~~
~~~~~~~~~~~~~:WWWi::::~~~~~~~:::~~:::~~~~~~~~~~~~::::::::::::~~~
~~~~~~~~~~~~~~:::::::~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
"""
)

VILLAGE = layout(
    """
YYYYYYYYYYYYMMMMMMMMMMMMMMMMMMMMYYYYYYYYYYYY
TYYTYYTYYTYYMMMMMMMMMMMMMMMMMMMMYYTYYTYYTYYT
YY[RRRRR]YTYMMMMMMMMMMMMMMMMMMMMYTY[RRRRR]YY
YT[RRRRR]TYYMMMMMMMMMMMMMMMMMMMMYYT[RRRRR]TY
TY[RRRRR]YYTMMMMMMMMMMMMMMMMMMMMTYY[RRRRR]YT
YYppppppp...MMMMMMMMMMMMMMMMMMMM...pppppppYY
YTppppppp...MMMMMMMMMDDMMMMMMMMM...pppppppTY
TYpQpDpQp...--------------------...pQpDpQpYT
YY...----------------------------------...YY
YT...----------------------------------...TY
TY.........*.L----------------L....*......YT
YY[RRRRR].....----------------.....[RRRRR]YY
YT[RRRRR].....----------------..*..[RRRRR]TY
TY[RRRRR].....-------uu-------..ww.[RRRRR]YT
YYppppppp.....-------uu-------..ww.pppppppYY
YTppppppp..C..----------------.....pppppppTY
TYpQpDpQp.....----------------.....pQpDpQpYT
YY...----------------------------------...YY
YT...----------------------------------...TY
TY............L-mmm------mmm-L..FFFFFFFFF.YT
YY..~~~~~~.....-mmm------mmm-...iiigggiii.YY
YT.~~~~~~~~....--------------...gggiiiggg.TY
TY.~~~~~~~~....-mmm------mmm-.............YT
YY..~~~~~~..*..-mmm------mmm-.............YY
YT.........*...*....----...*.....*........TY
TY[RRRRR]..[RRRRR]..----..[RRRRR]..[RRRRR]YT
YY[RRRRR]..[RRRRR]..----..[RRRRR]..[RRRRR]YY
YT[RRRRR]..[RRRRR]..----..[RRRRR]..[RRRRR]TY
TYppppppp..ppppppp..----..ppppppp..pppppppYT
YYppppppp..ppppppp..----..ppppppp..pppppppYY
YTpQpDpQp..pQpDpQp..----.spQpDpQp.apQpDpQpTY
TY...----------------------------------...YT
YY...----------------------------------...YY
MMMMMMMMMMMMMMMMMMMMM--MMMMMMMMMMMMMMMMMMMMM
MMMMMMMMMMMMMMMMMMMMM--MMMMMMMMMMMMMMMMMMMMM
MMMMMMMMMMMMMMMMMMMMM--MMMMMMMMMMMMMMMMMMMMM
MMMMMMMMMMMMMMMMMMMMM--MMMMMMMMMMMMMMMMMMMMM
TYYTYYTYYTYYTYYTYYTY.--.YTYYTYYTYYTYYTYYTYYT
YYTYYTYYTYYTYYTYYTYY.--.YYTYYTYYTYYTYYTYYTYY
YTYYTYYTYYTYYTYYTYYT.--.TYYTYYTYYTYYTYYTYYTY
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

CAVE = layout(
    """
@@@@@@@@@@@@@@@@@@@@@@@@@@@@
@@%%%%%%%%%@@@@@%%%%%%%%%%%@
@@%%%%%%%%%@@@@@%%%%%%%%%%%@
@@%%%%%%%%%@@@@@%%%%%%%%%%%@
@@,x,,,,,x,@@@@@,AAA,,,,,,,@
@@,X,,,,,X,@@@@@,x,,,,,,,x,@
@@,,,,@@,,,@@@@@,X,,,,,,,X,@
@@,,,,@@,,,@@@@@%%%%%,%%%%%@
@@%%%%@@,,,@@@@@%%%%%,%%%%%@
@@%%%%@@,,,%%%%@%%%%%,%%%%%@
@@%%%%@@,,,%%%%@@@@@@,@@@@@@
@@,,,,,,,,,%%%%@%%%%%,%%%%@@
@@,,x,,,,,,,,,,@%%%%%,%%%%@@
@@,,X,,,,,,,,,,,%%%%%,%%%%@@
@@%%%%%@@,,,x,,,,,,,,,,,,,@@
@@%%%%%@@,,,X,,,,,,,,,,,x,@@
@@%%%%%@@@@@,,,,,,,,,,,,X,@@
@@,,,,,@@@@@@@@@%%%%@,,,,,@@
@@,x,,,%%%%%%%%@%%%%@,,,,,@@
@@,X,,,%%%%%%%%@%%%%@,,,,,@@
@@,,,,,%%%%%%%%@,X,,,,,,,@@@
@@,,,,,,,,,,,,,,,,,,,,,,@@@@
@@@@@@@,,,,@@@@,,,>,,,@@@@@@
@@@@@@@@@@@@@@@@@@@@@@@@@@@@
"""
)
