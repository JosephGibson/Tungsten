"""The pressed helmet's chin strap: on someone's back its two ends would stand in the air on their cheeks, and on a
bowed head seen from behind they lay on the hair like a pair of eyes. There it is left out."""
import exact
from hook import *
WHOLE = Head.pot


@draws(Head, 'pot')
def pot(self):
    WHOLE(self)
    ahead = float(exact.by(exact.by(np.array(self.b.seg['head'].m), np.array([0.0, 1.0, 0.0])), np.array(sdf.TOWARD)))
    if abs(self.b.pose.lean) > 1 or self.b.pose.nod > .3 and ahead < 0:
        self.parts = [q for q in self.parts if q.name.split('#')[0] != 'chin']
    return self
