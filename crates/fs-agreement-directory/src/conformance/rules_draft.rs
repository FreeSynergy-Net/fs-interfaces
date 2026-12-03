//! The rules of the draft: R1, R2, R5 (structure), R6, K4 and K7 (`Terms::Open` at least the minimum).
//!
//! Pattern: Template method (the rules of one group, each one a few checks through the trait).

use super::cx::{Cx, pid};
use super::scenes;
use crate::agreements_v1::{
    Action, BasicValue, Decimal, Error, Measure, PersonRef, Position, PositionState, Problem, Role,
    Terms,
};
use crate::sample::build::{commitment, eur, iri, person, pieces, position};

pub(super) async fn rules(cx: &mut Cx<'_>) {
    let (s, b) = (person("zzconf-s"), person("zzconf-b"));
    let (sale, loan_bad) = (scenes::pairs(&s, &b), scenes::deposit(&s, &b));
    ok(cx, &s, &b, sale.clone(), "draft: a plain sale is valid").await;
    // R1
    let mut p = sale.clone();
    p.retain(|x| x.role != Role::Primary);
    has(
        cx,
        &s,
        &b,
        p,
        &Problem::NoPrimary,
        "R1: a draft without a primary is Invalid(NoPrimary)",
    )
    .await;
    let alone = vec![scenes::pairs(&s, &b).remove(4)];
    has(
        cx,
        &s,
        &b,
        alone,
        &Problem::NoPrimary,
        "R1: a voluntary position is never alone",
    )
    .await;
    // R2
    let mut p = sale.clone();
    p[0].for_positions = vec![pid(2)];
    has(
        cx,
        &s,
        &b,
        p,
        &Problem::ForwardReference,
        "R2: for_positions only point to smaller numbers",
    )
    .await;
    let mut p = sale.clone();
    p[1].for_positions.clear();
    has(
        cx,
        &s,
        &b,
        p,
        &Problem::ReciprocalWithoutTarget,
        "R2: a reciprocal needs a target",
    )
    .await;
    // R5
    let mut p = loan_bad.clone();
    p[3].for_positions.clear();
    has(
        cx,
        &s,
        &b,
        p,
        &Problem::ReturnWithoutSource,
        "R5: a return gives back exactly one position",
    )
    .await;
    let mut p = sale.clone();
    p[4].commitment.resource = Some(iri("https://market.example/resources/zzconf-x"));
    has(
        cx,
        &s,
        &b,
        p,
        &Problem::VoluntaryWithResource,
        "R5: a voluntary position carries no thing",
    )
    .await;
    let mut p = sale.clone();
    let c = commitment(&s, &b, Action::Use, "fs:Room", pieces("1"));
    p[0].commitment =
        crate::sample::build::with_resource(c, "https://market.example/resources/zzconf-room");
    has(
        cx,
        &s,
        &b,
        p,
        &Problem::UseWithoutEnd,
        "R5: the use of a thing needs time.end",
    )
    .await;
    // R6
    let mut p = sale.clone();
    p.remove(1);
    has(
        cx,
        &s,
        &b,
        p,
        &Problem::TermsMismatch(pid(1)),
        "R6: a sale needs a reciprocal",
    )
    .await;
    let gift = vec![{
        let c = commitment(&s, &b, Action::Transfer, "fs:Ticket", pieces("1"));
        position(1, Role::Primary, Some(Terms::Gift), c, &[])
    }];
    ok(cx, &s, &b, gift, "R6: a gift needs no reciprocal").await;
    // K4
    let mut p = sale.clone();
    p[0].state = PositionState::Fulfilled {
        by: s.clone(),
        evidence: None,
    };
    has(
        cx,
        &s,
        &b,
        p,
        &Problem::Field("state"),
        "K4: the positions of a draft are Active",
    )
    .await;
    let mut p = sale.clone();
    p[0].commitment.hold = Some(iri("https://market.example/holds/zzconf-early"));
    has(
        cx,
        &s,
        &b,
        p,
        &Problem::Field("hold"),
        "K4: a draft carries no lock yet",
    )
    .await;
    open_minimum(cx, &s, &b).await;
}

/// K7: with a minimum, an open primary must be paid at least that.
async fn open_minimum(cx: &mut Cx<'_>, s: &PersonRef, b: &PersonRef) {
    let intent = iri("https://market.example/intents/zzconf-open");
    if !cx
        .fx
        .set_minimum(&intent, &Measure::new(Decimal::from_i64(5), eur("1").unit))
    {
        cx.skip("K7: the fixture cannot set a minimum");
        return;
    }
    let low = scenes::open(s, b, "3.00");
    let want = Problem::TermsMismatch(pid(1));
    has(
        cx,
        s,
        b,
        low,
        &want,
        "K7: Terms::Open below the minimum is Invalid",
    )
    .await;
    ok(
        cx,
        s,
        b,
        scenes::open(s, b, "5.00"),
        "K7: Terms::Open at the minimum is valid",
    )
    .await;
    let mut none = scenes::open(s, b, "5.00");
    none.remove(1);
    has(
        cx,
        s,
        b,
        none,
        &want,
        "K7: Terms::Open with a minimum and no reciprocal is Invalid",
    )
    .await;
}

async fn prepare(
    cx: &mut Cx<'_>,
    s: &PersonRef,
    b: &PersonRef,
    ps: Vec<Position>,
) -> Result<(), Error> {
    let d = cx.draft("draft", b, ps);
    let token = d.offer.canonical();
    cx.desk(s)
        .prepare(&iri("https://market.example/"), d, &token)
        .await
        .map(|_| ())
}

async fn ok(cx: &mut Cx<'_>, s: &PersonRef, b: &PersonRef, ps: Vec<Position>, rule: &str) {
    let r = prepare(cx, s, b, ps).await;
    cx.ensure(r.is_ok(), rule);
}

async fn has(
    cx: &mut Cx<'_>,
    s: &PersonRef,
    b: &PersonRef,
    ps: Vec<Position>,
    problem: &Problem,
    rule: &str,
) {
    let r = prepare(cx, s, b, ps).await;
    cx.ensure(
        matches!(r, Err(Error::Invalid(p)) if p.contains(problem)),
        rule,
    );
}
