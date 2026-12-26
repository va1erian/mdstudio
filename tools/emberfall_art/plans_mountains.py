"""The plan of the mountains and of the camp of the bandits: see `plans.py`.

    .  grass          *  flowers        i  high grass     -  path, trodden earth
    ,  snow           #  bare rock      ^  peaks          %  cliff, two cells high
    S  steps          ~  water          W  waterfall      s  sign
    A  fir            a  fir with snow  B  boulder        b  boulder in the snow
    P  palisade       g  grave
    =  bridge over water, and J over the cliffs beside it
    h  hut            T  tent           M  tent of the chief
    f  fire place     o  log to sit on  L  lookout
    C  crate          l  barrel         k  table          q  box of coins

Every way up is a flight of steps in a cliff. The levels meet nowhere else, as bare
rock is around them, and only the bridge leads over the gorge.
"""

from plans import layout

MOUNTAINS = layout(
    """
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
^^##################################^^^^^^^^^^
^^#####%%%%%%%%%%%%%%%%%%%%%%#######^^^^^^^^^^
^^#####%%%%%%%%%%%%%%%%%%%%%%#######^^^^^^^^^^
^^#%%%%--------MMMMMM--------%%%%%%#########^^
^^#%%%%--------MMMMMM---kk---%%%%%%##a,b,a##^^
^^#-----TTT----MMMMMM------q-------##,,,,,##^^
^^#-----TTT-----------l----------C-##,,,,,##^^
^^#-TTT------C----------TTT--------##,,,,,##^^
^^#-TTT-----------ff----TTT---LLL--##,,,,,##^^
^^#-----TTT---ooo-ff-ooo--TTT-LLL--#%%SS%%%#^^
^^#lC---TTT---------------TTT------#%%SS%%%#^^
^^#--------------------------------#,,,,,,##^^
^^#PPPPPPPPPPPPPPP--PPPPPPPPPPPPPPP#,,,,,,##^^
^^#,a,,,,,a,a,,,,,--,,,,,,,,,,,,,,,,,,a,,,##^^
^^#,,,,-------------,,,,s,,b,a,,,,,,,,,,,,##^^
^^#,a,,--,,,,,,,,,,,,,,,,,,,,,,,,,%%%%%%%%%##^
^^%WW%%SS%%%%%%%%%%%,,,,,,a,,,aa,,%%%%%%%%%##^
^^%WW%%SS%%%%%%%%%%%%%%%%%%%%%%%%%..AAA..AAA#^
^#A~~..--..A.hhhh...%%%%%%%%%%%%%%.iiiiiAAAA#^
^#.~~..--....hhhh.A...*.A.A..*..A..iiii..gAA#^
^#A~~..---------------------------.iiii...AA#^
^#.~~....*%%%%%%%%%%%%..A.*...A.-C..AiiAAAAA#^
^%%WW%%%%%%%%%%%%%%%%%%%%%%%%%%%JJ%%%%%%%%%%#^
^%%WW%%%%%~~~~~~~~~~~~%%%%%%%%%%JJ%%%%%%%%%%#^
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~==~~~~~~~~~~~~
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~==~~~~~~~~~~~~
^###############################JJ############
^#AAA...A....############.A.*.A.--..A.AAAAAA#^
^#AAAA...iii.#.*...A..*.#..A...A--...A*.AAAA#^
^#AA....iiiiA#..*.....*.#.....----iii...AAAA#^
^#.A.*...iii.%%%%%%%%%SS%*...A--..iiiii..AAA#^
^#AA.--......%%%%%%%%%SS%...A.--.iiiiii...AA#^
^#.AA---------------------------..iii..A...B#^
^#AA.--.*...A%%%%%%%%%%%%%%.A*..A.A...A%%%%%%^
^%%%%SS%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%^
^%%%%SS%%%%%%.A*..A...A*..A%%%%%%%%%%%%.AAAA^^
AAA*.--.*......A..iiii...A.*...AA...AAAAAAAAAA
AAAA.--...A..iiiiii...*...A.....*..A.AAAA..AAA
AAAAA-------------------.*...iii......AA....AA
AAAAAAAA.........A.A..--A..iiiiiii.........iAA
AAAAAAAAAA.AA.A.AAA.A.--AA.A.iii.AAAAA.iiiiAAA
AAAAAAAAAAAAAAAAAAAAA.--AAAAA.AAAAAAAAAAAAAAAA
AAAAAAAAAAAAAAAAAAAAAA--AAAAAAAAAAAAAAAAAAAAAA
"""
)
