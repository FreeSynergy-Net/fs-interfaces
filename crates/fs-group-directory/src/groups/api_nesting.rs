//! Trait `GroupNestings`: nestings between groups (edges with a mode, requests, ancestors, descendants).
//!
//! Pattern: Role Interface / Interface Segregation (one narrow port of the contract `groups`; every method is required, no Null Object).

use super::shared::{ObjectId, Revision};
use super::{
    NestOutcome, Nesting, NestingEffect, NestingMode, NestingRequest, NestingSide, RequestAnswer,
    RequestSide, Result,
};
use async_trait::async_trait;

/// Nestings of groups; the rule and the modes are in `nesting.rs`. Capability `group.nest`.
#[async_trait]
pub trait GroupNestings: Send + Sync {
    /// Kante "Kind gehört zu Eltern" mit Modus. `BottomUp`: Mitglieder zählen nach oben, die Rechte der oberen
    /// Gruppe gelten für alle darunter. `TopDown`: Mitgliedschaft fließt nach unten, Rechte fließen nach oben
    /// (Chefs in `member` von Vizechefs: Chefs dürfen, was die Vizechefs dürfen, und sind auch deren wirksame
    /// Mitglieder). Die fragende Person braucht `Manage` an mindestens einer Seite; an beiden: `Linked`, sonst
    /// `Requested` an die andere Seite. Geprüft (auch beim Zustimmen erneut): `Cycle` (auch Selbstkante und
    /// umgekehrtes Paar), `TooDeep`, `ModeConflict` (sensibel, beide Richtungen), `Single` ist nur Anzeige, nicht gespiegelt; schon
    /// da: `AlreadyThere` (Kante in gleichem oder anderem Modus, oder offene Anfrage; trägt die Id).
    async fn request_nesting(
        &self,
        child: ObjectId,
        parent: ObjectId,
        mode: NestingMode,
    ) -> Result<NestOutcome>;
    /// Was die Kante (oder ein Moduswechsel auf `mode`) bewirken würde, ohne zu schreiben; gleiche Prüfungen.
    /// `Manage` an einer Seite nötig, also für eine KI nie (`NotFound`, wenn eine Seite eine Admin-/sensible
    /// Gruppe ist, `nesting.rs`; sonst `Forbidden`); Zahlen nur über sichtbare Gruppen.
    async fn nesting_effect(
        &self,
        child: ObjectId,
        parent: ObjectId,
        mode: NestingMode,
    ) -> Result<NestingEffect>;
    /// Bestätigte Kanten der Gruppe auf einer Seite (Baumansicht mit Modus je Kante).
    async fn nestings(&self, group: ObjectId, side: NestingSide) -> Result<Vec<Nesting>>;
    /// Anfragen, an denen die Gruppe beteiligt ist, älteste zuerst (`Manage` an der Gruppe nötig).
    async fn nesting_requests(
        &self,
        group: ObjectId,
        side: RequestSide,
    ) -> Result<Vec<NestingRequest>>;
    /// Nur wer die gefragte Seite verwaltet. Eine KI nie (nach der Sichtbarkeitsregel, `nesting.rs`):
    /// `Forbidden { right: Manage }`, weil `Manage` für sie
    /// nie gilt (ADR 0056 Punkt 6). Zustimmen setzt die Kante bzw. den Modus und prüft alles erneut; hat sich die
    /// Kante seit der Anfrage geändert (`ChangeMode.from` stimmt nicht mehr), folgt `Changed`.
    async fn answer_nesting_request(
        &self,
        request: ObjectId,
        expected: Revision,
        answer: RequestAnswer,
    ) -> Result<NestingRequest>;
    /// Wer die Anfrage stellte oder die fragende Seite verwaltet.
    async fn withdraw_nesting_request(
        &self,
        request: ObjectId,
        expected: Revision,
    ) -> Result<NestingRequest>;
    /// Modus einer Kante ändern. Zu `Single` (Abschwächen) genügt `Manage` an einer Seite und gilt sofort;
    /// Verstärken oder Richtungswechsel braucht beide Seiten wie `request_nesting`, mit den gleichen Prüfungen
    /// . Gleicher Modus: `AlreadyThere`.
    async fn change_nesting_mode(
        &self,
        nesting: ObjectId,
        expected: Revision,
        mode: NestingMode,
    ) -> Result<NestOutcome>;
    /// Kante lösen: `Manage` an einer Seite genügt (Austritt geht immer). Offene Anfragen dieser Kante stehen
    /// danach auf `Withdrawn`.
    async fn remove_nesting(&self, nesting: ObjectId, expected: Revision) -> Result<()>;
    /// Alle Vorfahren (alle Modi), Breitensuche, jede Gruppe einmal; endet auch auf Fremddaten mit Schleife.
    /// Nur Gruppen, die die fragende Person lesen darf (sensible und verborgene fehlen, auch auf dem Weg; für
    /// eine KI auch Admin-Gruppen).
    async fn ancestors(&self, id: ObjectId) -> Result<Vec<ObjectId>>;
    /// Alle Nachkommen, wie `ancestors` (gleicher Sichtbarkeitsfilter).
    async fn descendants(&self, id: ObjectId) -> Result<Vec<ObjectId>>;
}
