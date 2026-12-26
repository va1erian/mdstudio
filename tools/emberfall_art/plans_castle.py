"""The plan of the castle, in the letters of `plans.py` and these:

    d  steps of the dais     H  the throne         I  pillar
    L  candelabra            G  globe              M  armour on a stand
    c  table

Walls are seen from the front where a room begins below them: three cells high, or
four in the throne room. The king sits in the middle cell of the throne.
"""

from plans import layout

CASTLE = layout(
    """
@@@@@@@@@@@@@@@@@@@@@@@@@@@@@
@@@@@@%%%%%%%%%%%%%%%%%@@@@@@
@@@@@@%%%%%%%%%%%%%%%%%@@@@@@
@@@@@@%%%%%%%%%%%%%%%%%@@@@@@
@@@@@@%%%%%%%%%%%%%%%%%@@@@@@
@@@@@@_____ddHHHdd_____@@@@@@
@@@@@@_____ddHHHdd_____@@@@@@
@@@@@@_____ddtttdd_____@@@@@@
@@@@@@__I__ddtttdd__I__@@@@@@
@@@@@@____L__ttt__L____@@@@@@
@@@@@@_______ttt_______@@@@@@
@@@@@@__I____ttt____I__@@@@@@
@@@@@@_______ttt_______@@@@@@
@%%%%%%%@%%%%ttt%%%%@%%%%%%%@
@%%%%%%%@%%%%ttt%%%%@%%%%%%%@
@%%%%%%%@%%%%ttt%%%%@%%%%%%%@
@_______%____ttt____%_______@
@_______%____ttt____%l______@
@__cccG_%__I_ttt_I__%__cccc_@
@____________ttt____________@
@____________ttt_____l_____l@
@%%%%%%%@____ttt____@%%%%%%%@
@%%%%%%%@__I_ttt_I__@%%%%%%%@
@%%%%%%%@____ttt____@%%%%%%%@
@bb__bb_%____ttt____@M_____M@
@bb__bb_%____ttt____%_______@
@______l%__I_ttt_I__%l______@
@____________ttt____%ll_____@
@____________ttt____________@
@@@@@@@@@@@@@DDD@@@@@@@@@@@@@
"""
)
