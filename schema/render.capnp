# fs-runner-html contract: render — DRAFT 0.1 (2026-11-30)
#
# STATUS: DRAFT (ADR 0045: draft -> tested by >= 2 independent consumers -> 1.0 -> only version jumps). Owner program: fs-runner-html.
# Lives in fs-interfaces (ADR 0045, 0050). Consumers so far: none (0 of 2; planned: the HTML mode of fs-themes, the help preview of fs-texts).
# Provider: fs-runner-html (its own process; the engine behind it, Blitz or another, is the provider's business and never part of this file).
#
# One call, one picture: HTML/CSS as text or as a `file:` / `data:` address, a surface (width, height) and a scale go in; an RGBA8 picture comes out.
#
# * Stateless. The provider keeps nothing between two calls; the same request gives the same picture (as far as the engine is deterministic).
# * No network, no script, ever, as far as this contract goes: there is no field to switch either on. A provider answers an address with a scheme
#   other than `file:` or `data:` with a `Problem` of type `unsupportedProblemType` (status 501, `detail` = the capability id `render.html.net`),
#   scripts are not run (`render.html.script`). Both are reported by `supportReport` as `supported = false`; nobody hands the provider what it cannot do.
# * Files: only below `root`. A `file:` address that points outside `root` (also by `..` or by a link) is refused with a Problem of status 403.
#   `root` empty = no `file:` address is read at all.
# * Errors: a method that cannot give a picture sets `problem` (RFC 9457, `common.capnp`) and `image` is empty (width and height 0). The caller
#   checks `problem` FIRST (`problem.type` empty = no problem). Things that did not stop the picture (a blocked address, a CSS part the engine
#   does not know) come in `warnings`, each a `Problem`; the picture is there.
# * The picture is an ephemeral display value, not a stored image; storing it is the job of the picture module (ADR "Bilder"), not of this contract.
# * No toolkit or GPU type in this file (no window, texture, device or surface handle): only numbers, text and bytes.
#
# Evolution rules: only append, never renumber.
@0xb26b4988ebbe0f5f;

using C = import "common.capnp";
using Problem = C.Problem;
using SupportReport = C.SupportReport;

# Pattern: State – the colour scheme the page is rendered for; it answers `@media (prefers-color-scheme)` of the page.
enum ColorScheme {
  light @0;
  dark  @1;
}

# Pattern: Value object – what is to be drawn: exactly one of the two members.
struct Source {
  union {
    html    @0 :Text;       # the HTML text itself (CSS may be inside or linked by `file:` / `data:` below `root`)
    address @1 :Text;       # `file:` (below `root` only) or `data:`; any other scheme is refused (see the top of this file)
  }
}

# Pattern: Value object – the size of the drawing area in CSS pixels (before `scale`).
struct Surface {
  width     @0 :UInt32;     # CSS pixels; 0 is refused (`problem` status 400)
  height    @1 :UInt32;     # CSS pixels; 0 = as high as the content, but at most `maxHeight`
  maxHeight @2 :UInt32;     # upper limit for `height` 0 and for a `height` that is larger; 0 = the provider's own limit (see `Limits`)
}

# Pattern: Value object – one request: everything needed for one picture.
struct RenderRequest {
  source          @0 :Source;
  root            @1 :Text;            # directory (path or `file:` address) below which files may be read; empty = no file is read
  surface         @2 :Surface;
  scale           @3 :Float32;         # device pixels per CSS pixel (1.0 = as is, 2.0 = double); 0 = 1.0
  colorScheme     @4 :ColorScheme;
  userStylesheets @5 :List(Text);      # CSS texts laid over the page (e.g. a theme); no addresses, no `@import` of a network address
}

# Pattern: Value object – a picture in memory: RGBA, 8 bits per channel, rows from top to bottom, no padding between rows
# (`rgba8` holds exactly width * height * 4 bytes). Not a toolkit type; a consumer wraps it in its own.
struct Image {
  width         @0 :UInt32;          # device pixels (surface width * scale, rounded)
  height        @1 :UInt32;
  rgba8         @2 :Data;
  premultiplied @3 :Bool;            # true = colour channels are multiplied by alpha; false = straight alpha
}

# Pattern: Value object – the answer of `render`; read `problem` first.
struct RenderResult {
  image    @0 :Image;
  problem  @1 :Problem;              # set (type not empty) = no picture
  warnings @2 :List(Problem);        # things that did not stop the picture: a refused address, an unknown CSS part
}

# Pattern: Value object – what the provider will do at most; asked before a request is made, so that no request is sent that must fail.
struct Limits {
  maxWidth   @0 :UInt32;             # CSS pixels
  maxHeight  @1 :UInt32;
  maxPixels  @2 :UInt64;             # device pixels of one picture (width * height * scale squared)
  maxScale   @3 :Float32;
}

# Pattern: Adapter behind a Facade – the one door to an HTML renderer: the engine behind it (Blitz, later perhaps another) is adapted to
# this interface and can be exchanged without a consumer noticing; the process is the facade. Stateless: one call = one picture.
# Capability ids (ADR 0068): `render.html` (the call), and, as entries of `supportReport` only, `render.html.net` and `render.html.script`
# (both always `supported = false`), `render.html.css.<part>` (a CSS part the engine does not draw, e.g. `render.html.css.container-queries`).
interface Renderer {
  # What this provider can and cannot do (ADR 0045): one `Support` per capability id above; `supported = false` carries a `reason`.
  supportReport @0 () -> (report :SupportReport);

  # Draws the page. `render.html`
  render @1 (request :RenderRequest) -> (result :RenderResult);

  # The limits of this provider.
  limits @2 () -> (limits :Limits);
}
