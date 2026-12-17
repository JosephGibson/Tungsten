//! A column lease: a query's columns lent by value for one call of
//! [`crate::workers::lease_map`], so `D-311`'s map workers read and write a
//! system's World columns with no `unsafe` and no borrow of the World.
//!
//! A lease names its items as a tuple of `&'static A` (read: each matching
//! archetype's column moves whole into the fork, three words, and every
//! participant reads it), `&'static mut A` (written: the column is cut into
//! owned chunks of rows, each one participant's at a time, and joined back
//! in index order), `Option<&'static A>`, `Option<&'static mut A>` and
//! `Entity`. `'static` says only that an item names an owned column: a
//! chunk's rows come back as the query's own items over the call's borrow,
//! so a lease's row loop is a `query_mut` loop's body. A written row's value
//! moves bitwise once out and once back; a heap-owning component moves its
//! inline size only.
//!
//! `Send` and `Sync` are bounds of the items alone, never of a component or
//! a resource (`D-131`): `&'static A` needs `A: Send + Sync`, `&'static mut
//! A` needs `A: Send`. A component that is neither stays a component; a
//! lease that names it does not compile:
//!
//! ```compile_fail
//! use std::rc::Rc;
//! use tungsten_core::ecs::lease::LeaseRows;
//! use tungsten_core::{World, workers};
//!
//! struct Counted(Rc<u32>);
//!
//! fn read(_: &(), rows: LeaseRows<'_, (&'static Counted,)>, _: &mut Vec<()>) {
//!     for (counted,) in rows {
//!         let _ = *counted.0;
//!     }
//! }
//!
//! let mut world = World::new();
//! workers::lease_map::<(&'static Counted,), (), _, _>(&mut world, (), 64, 1_024, &mut Vec::new(), read);
//! ```
//!
//! The same lease over a `Send + Sync` column compiles:
//!
//! ```
//! use tungsten_core::ecs::lease::LeaseRows;
//! use tungsten_core::{World, workers};
//!
//! struct Counted(u32);
//!
//! fn read(_: &(), rows: LeaseRows<'_, (&'static Counted,)>, _: &mut Vec<()>) {
//!     for (counted,) in rows {
//!         let _ = counted.0;
//!     }
//! }
//!
//! let mut world = World::new();
//! workers::lease_map::<(&'static Counted,), (), _, _>(&mut world, (), 64, 1_024, &mut Vec::new(), read);
//! ```

use std::any::TypeId;
use std::ops::Range;

use super::World;
use super::archetype::{AnyColumn, Archetype};
use super::entity::Entity;
use super::query::{QueryData, QueryFilter, QueryItem};

mod sealed {
    pub trait Item {}
    pub trait Data {}
}

/// One archetype's columns as a lease takes them and puts them back.
pub struct LeaseColumns<'w> {
    types: &'w [TypeId],
    columns: &'w mut [Box<dyn AnyColumn>],
    entities: &'w mut Vec<Entity>,
}

impl<'w> LeaseColumns<'w> {
    fn of(arch: &'w mut Archetype) -> Self {
        let Archetype {
            component_types,
            columns,
            entities,
            ..
        } = arch;
        Self {
            types: component_types,
            columns,
            entities,
        }
    }

    fn column<A: 'static>(&mut self) -> Option<&mut Vec<A>> {
        let index = self.types.iter().position(|&t| t == TypeId::of::<A>())?;
        Some(
            &mut self.columns[index]
                .typed_mut::<A>()
                .expect("column type matches its key")
                .0,
        )
    }
}

/// The panic of a column that came back without every row of its
/// archetype: a lease moves rows out and back and never adds or drops one.
const KEPT: &str = "a lease kept its rows";

/// Puts `column` back where `slot` holds the archetype's emptied column,
/// then checks it holds the archetype's rows.
fn put_back<A>(slot: &mut Vec<A>, column: Vec<A>, rows: usize) {
    *slot = column;
    assert_eq!(slot.len(), rows, "{KEPT}");
}

/// One item of a lease. Sealed: implemented for the five query items.
pub trait LeaseItem: sealed::Item + 'static {
    /// The item as a query item over a borrow of `'a`.
    type Query<'a>: QueryItem<'a>;
    /// One archetype's read side, shared by every participant.
    #[doc(hidden)]
    type Lent: Send + Sync;
    /// One chunk's written side, one participant's at a time.
    #[doc(hidden)]
    type Part: Send + Default;

    #[doc(hidden)]
    #[must_use]
    fn is_entity() -> bool {
        false
    }
    #[doc(hidden)]
    fn take(columns: &mut LeaseColumns<'_>) -> (Self::Lent, Self::Part);
    #[doc(hidden)]
    fn restore(columns: &mut LeaseColumns<'_>, lent: Self::Lent, part: Self::Part, rows: usize);
    #[doc(hidden)]
    fn split_tail(whole: &mut Self::Part, from: usize, chunk: &mut Self::Part);
    #[doc(hidden)]
    fn rejoin(whole: &mut Self::Part, chunk: &mut Self::Part);
    #[doc(hidden)]
    fn slice<'a>(
        lent: &'a Self::Lent,
        chunk: &'a mut Self::Part,
        rows: Range<usize>,
    ) -> <Self::Query<'a> as QueryItem<'a>>::Slice;
}

const HELD: &str = "a leased archetype holds each required column";

impl<A: Send + Sync + 'static> sealed::Item for &'static A {}

impl<A: Send + Sync + 'static> LeaseItem for &'static A {
    type Query<'a> = &'a A;
    type Lent = Vec<A>;
    type Part = ();

    fn take(columns: &mut LeaseColumns<'_>) -> (Vec<A>, ()) {
        (std::mem::take(columns.column::<A>().expect(HELD)), ())
    }

    fn restore(columns: &mut LeaseColumns<'_>, lent: Vec<A>, (): (), rows: usize) {
        put_back(columns.column::<A>().expect(HELD), lent, rows);
    }

    fn split_tail((): &mut (), _: usize, (): &mut ()) {}

    fn rejoin((): &mut (), (): &mut ()) {}

    fn slice<'a>(lent: &'a Vec<A>, (): &'a mut (), rows: Range<usize>) -> &'a [A] {
        &lent[rows]
    }
}

impl<A: Send + 'static> sealed::Item for &'static mut A {}

impl<A: Send + 'static> LeaseItem for &'static mut A {
    type Query<'a> = &'a mut A;
    type Lent = ();
    type Part = Vec<A>;

    fn take(columns: &mut LeaseColumns<'_>) -> ((), Vec<A>) {
        ((), std::mem::take(columns.column::<A>().expect(HELD)))
    }

    fn restore(columns: &mut LeaseColumns<'_>, (): (), part: Vec<A>, rows: usize) {
        put_back(columns.column::<A>().expect(HELD), part, rows);
    }

    fn split_tail(whole: &mut Vec<A>, from: usize, chunk: &mut Vec<A>) {
        chunk.extend(whole.drain(from..));
    }

    fn rejoin(whole: &mut Vec<A>, chunk: &mut Vec<A>) {
        whole.append(chunk);
    }

    fn slice<'a>((): &'a (), chunk: &'a mut Vec<A>, _: Range<usize>) -> &'a mut [A] {
        chunk
    }
}

impl<A: Send + Sync + 'static> sealed::Item for Option<&'static A> {}

impl<A: Send + Sync + 'static> LeaseItem for Option<&'static A> {
    type Query<'a> = Option<&'a A>;
    type Lent = Option<Vec<A>>;
    type Part = ();

    fn take(columns: &mut LeaseColumns<'_>) -> (Option<Vec<A>>, ()) {
        (columns.column::<A>().map(std::mem::take), ())
    }

    fn restore(columns: &mut LeaseColumns<'_>, lent: Option<Vec<A>>, (): (), rows: usize) {
        if let Some(lent) = lent {
            put_back(columns.column::<A>().expect(HELD), lent, rows);
        }
    }

    fn split_tail((): &mut (), _: usize, (): &mut ()) {}

    fn rejoin((): &mut (), (): &mut ()) {}

    fn slice<'a>(lent: &'a Option<Vec<A>>, (): &'a mut (), rows: Range<usize>) -> Option<&'a [A]> {
        lent.as_deref().map(|column| &column[rows])
    }
}

impl<A: Send + 'static> sealed::Item for Option<&'static mut A> {}

impl<A: Send + 'static> LeaseItem for Option<&'static mut A> {
    type Query<'a> = Option<&'a mut A>;
    type Lent = ();
    type Part = Option<Vec<A>>;

    fn take(columns: &mut LeaseColumns<'_>) -> ((), Option<Vec<A>>) {
        ((), columns.column::<A>().map(std::mem::take))
    }

    fn restore(columns: &mut LeaseColumns<'_>, (): (), part: Option<Vec<A>>, rows: usize) {
        if let Some(part) = part {
            put_back(columns.column::<A>().expect(HELD), part, rows);
        }
    }

    fn split_tail(whole: &mut Option<Vec<A>>, from: usize, chunk: &mut Option<Vec<A>>) {
        if let Some(whole) = whole {
            chunk
                .get_or_insert_with(Vec::new)
                .extend(whole.drain(from..));
        }
    }

    fn rejoin(whole: &mut Option<Vec<A>>, chunk: &mut Option<Vec<A>>) {
        if let (Some(whole), Some(chunk)) = (whole, chunk) {
            whole.append(chunk);
        }
    }

    fn slice<'a>(
        (): &'a (),
        chunk: &'a mut Option<Vec<A>>,
        _: Range<usize>,
    ) -> Option<&'a mut [A]> {
        chunk.as_deref_mut()
    }
}

impl sealed::Item for Entity {}

impl LeaseItem for Entity {
    type Query<'a> = Entity;
    /// The archetype's entity list, moved out and back.
    type Lent = Vec<Entity>;
    type Part = ();

    fn is_entity() -> bool {
        true
    }

    fn take(columns: &mut LeaseColumns<'_>) -> (Vec<Entity>, ()) {
        (std::mem::take(columns.entities), ())
    }

    fn restore(columns: &mut LeaseColumns<'_>, lent: Vec<Entity>, (): (), rows: usize) {
        put_back(columns.entities, lent, rows);
    }

    fn split_tail((): &mut (), _: usize, (): &mut ()) {}

    fn rejoin((): &mut (), (): &mut ()) {}

    fn slice<'a>(lent: &'a Vec<Entity>, (): &'a mut (), rows: Range<usize>) -> &'a [Entity] {
        &lent[rows]
    }
}

/// What a lease lends of each matching archetype: a tuple of up to eight
/// [`LeaseItem`]s, its components distinct and the entity at most once.
/// Sealed.
pub trait LeaseData: sealed::Data + 'static {
    /// The rows' items over a borrow of `'a`: the query the lease stands for.
    type Query<'a>: QueryData<'a>;
    /// One archetype's read sides.
    #[doc(hidden)]
    type Lent: Send + Sync;
    /// One chunk's written sides.
    #[doc(hidden)]
    type Part: Send + Default;

    #[doc(hidden)]
    fn entities() -> usize;
    #[doc(hidden)]
    fn take(columns: &mut LeaseColumns<'_>) -> (Self::Lent, Self::Part);
    #[doc(hidden)]
    fn restore(columns: &mut LeaseColumns<'_>, lent: Self::Lent, part: Self::Part, rows: usize);
    #[doc(hidden)]
    fn split_tail(whole: &mut Self::Part, from: usize, chunk: &mut Self::Part);
    #[doc(hidden)]
    fn rejoin(whole: &mut Self::Part, chunk: &mut Self::Part);
    #[doc(hidden)]
    fn slices<'a>(
        lent: &'a Self::Lent,
        chunk: &'a mut Self::Part,
        rows: Range<usize>,
    ) -> <Self::Query<'a> as QueryData<'a>>::Slices;

    /// Panics, naming the lease, when it names the entity twice: its list
    /// moves out once. A component named twice is the query's own refusal
    /// ([`QueryData::check_access`]).
    #[doc(hidden)]
    fn check_entities() {
        assert!(
            Self::entities() <= 1,
            "{}: a lease names the entity once",
            std::any::type_name::<Self>()
        );
    }
}

macro_rules! tuple_lease {
    ($($T:ident $l:ident $p:ident $c:ident),+) => {
        impl<$($T: LeaseItem),+> sealed::Data for ($($T,)+) {}

        impl<$($T: LeaseItem),+> LeaseData for ($($T,)+) {
            type Query<'a> = ($($T::Query<'a>,)+);
            type Lent = ($($T::Lent,)+);
            type Part = ($($T::Part,)+);

            fn entities() -> usize {
                0 $(+ usize::from($T::is_entity()))+
            }

            fn take(columns: &mut LeaseColumns<'_>) -> (Self::Lent, Self::Part) {
                $(let ($l, $p) = $T::take(columns);)+
                (($($l,)+), ($($p,)+))
            }

            fn restore(
                columns: &mut LeaseColumns<'_>,
                lent: Self::Lent,
                part: Self::Part,
                rows: usize,
            ) {
                let ($($l,)+) = lent;
                let ($($p,)+) = part;
                $($T::restore(columns, $l, $p, rows);)+
            }

            fn split_tail(whole: &mut Self::Part, from: usize, chunk: &mut Self::Part) {
                let ($($p,)+) = whole;
                let ($($c,)+) = chunk;
                $($T::split_tail($p, from, $c);)+
            }

            fn rejoin(whole: &mut Self::Part, chunk: &mut Self::Part) {
                let ($($p,)+) = whole;
                let ($($c,)+) = chunk;
                $($T::rejoin($p, $c);)+
            }

            fn slices<'a>(
                lent: &'a Self::Lent,
                chunk: &'a mut Self::Part,
                rows: Range<usize>,
            ) -> <Self::Query<'a> as QueryData<'a>>::Slices {
                let ($($l,)+) = lent;
                let ($($c,)+) = chunk;
                ($($T::slice($l, $c, rows.clone()),)+)
            }
        }
    };
}

tuple_lease!(T0 l0 p0 c0);
tuple_lease!(T0 l0 p0 c0, T1 l1 p1 c1);
tuple_lease!(T0 l0 p0 c0, T1 l1 p1 c1, T2 l2 p2 c2);
tuple_lease!(T0 l0 p0 c0, T1 l1 p1 c1, T2 l2 p2 c2, T3 l3 p3 c3);
tuple_lease!(T0 l0 p0 c0, T1 l1 p1 c1, T2 l2 p2 c2, T3 l3 p3 c3, T4 l4 p4 c4);
tuple_lease!(T0 l0 p0 c0, T1 l1 p1 c1, T2 l2 p2 c2, T3 l3 p3 c3, T4 l4 p4 c4, T5 l5 p5 c5);
tuple_lease!(T0 l0 p0 c0, T1 l1 p1 c1, T2 l2 p2 c2, T3 l3 p3 c3, T4 l4 p4 c4, T5 l5 p5 c5, T6 l6 p6 c6);
tuple_lease!(T0 l0 p0 c0, T1 l1 p1 c1, T2 l2 p2 c2, T3 l3 p3 c3, T4 l4 p4 c4, T5 l5 p5 c5, T6 l6 p6 c6, T7 l7 p7 c7);

/// One chunk's rows as the lease's query items, and where the chunk starts
/// in the lease's order (archetype order, then row order: the query's).
pub struct LeaseRows<'a, Q: LeaseData> {
    start: usize,
    rows: <Q::Query<'a> as QueryData<'a>>::Iter,
}

impl<'a, Q: LeaseData> LeaseRows<'a, Q> {
    pub(crate) fn new(start: usize, rows: <Q::Query<'a> as QueryData<'a>>::Iter) -> Self {
        Self { start, rows }
    }

    /// The index of the chunk's first row in the lease's order, which a
    /// serial pass's row counter reads.
    #[must_use]
    pub fn start(&self) -> usize {
        self.start
    }
}

impl<'a, Q: LeaseData> Iterator for LeaseRows<'a, Q> {
    type Item = Q::Query<'a>;

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        self.rows.next()
    }

    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.rows.size_hint()
    }
}

/// The archetypes a lease took: each one's index and rows, its read sides
/// and its written sides whole.
pub(crate) struct Leased<Q: LeaseData> {
    pub(crate) archetypes: Vec<(usize, usize)>,
    pub(crate) lents: Vec<Q::Lent>,
    pub(crate) wholes: Vec<Q::Part>,
}

/// A lease selects archetypes by its query's own test, so a lease and the
/// query loop it replaced share one shape key in the storage's matches
/// cache: converting a system adds no entry and no allocation.
impl World {
    /// The rows a lease of `Q` over `F` lends.
    pub(crate) fn lease_len<Q: LeaseData, F: QueryFilter>(&self) -> usize {
        let matched = self.archetypes.matching(
            <Q::Query<'static> as QueryData<'static>>::matches,
            F::matches,
        );
        super::world::set_bits(&matched)
            .map(|index| self.archetypes.archetypes[index].entities.len())
            .sum()
    }

    /// Moves `Q`'s columns of every matching archetype with rows out of the
    /// World, in archetype order: no copy, three words a column. Checks the
    /// lease's items first, so a refused lease moves nothing.
    pub(crate) fn lease_take<Q: LeaseData, F: QueryFilter>(&mut self) -> Leased<Q> {
        Q::check_entities();
        <Q::Query<'static> as QueryData<'static>>::check_access();
        let matched = self.archetypes.matching(
            <Q::Query<'static> as QueryData<'static>>::matches,
            F::matches,
        );
        let mut leased = Leased {
            archetypes: Vec::new(),
            lents: Vec::new(),
            wholes: Vec::new(),
        };
        for index in super::world::set_bits(&matched) {
            let arch = &mut self.archetypes.archetypes[index];
            let rows = arch.entities.len();
            if rows == 0 {
                continue;
            }
            let (lent, whole) = Q::take(&mut LeaseColumns::of(arch));
            leased.archetypes.push((index, rows));
            leased.lents.push(lent);
            leased.wholes.push(whole);
        }
        leased
    }

    /// Puts a lease's columns back where [`Self::lease_take`] took them, each
    /// checked to hold its archetype's rows.
    pub(crate) fn lease_restore<Q: LeaseData>(&mut self, leased: Leased<Q>) {
        let Leased {
            archetypes,
            lents,
            wholes,
        } = leased;
        for ((&(index, rows), lent), whole) in archetypes.iter().zip(lents).zip(wholes) {
            let arch = &mut self.archetypes.archetypes[index];
            Q::restore(&mut LeaseColumns::of(arch), lent, whole, rows);
            assert_eq!(arch.entities.len(), rows, "{KEPT}");
        }
    }
}
