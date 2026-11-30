# fs-runner-html contract: render — DRAFT 0.1 (2026-11-30)
#
# STATUS: DRAFT (ADR 0045: draft -> tested by >= 2 independent consumers -> 1.0 -> only version jumps). Owner program: fs-runner-html.
# Lives in fs-interfaces (ADR 0045, 0050). Consumers so far: none (0 of 2; planned: the HTML mode of fs-themes, the help preview of fs-texts).
# Provider: fs-runner-html (its own process; the engine behind it is the provider's business and never part of this file).
#
# One call, one picture: HTML/CSS as text or as a `file:` / `data:` address, a surface (width, height) and a scale go in; an RGBA8 picture comes out.
#
# * Stateless. The provider keeps nothing between two calls; the same request gives the same picture (as far as the engine is deterministic).
# * No network, no script, ever, as far as this contract goes: there is no field to switch either on. Both are reported by `supportReport`
#   as `supported = false` (`render.html.net`, `render.html.script`); nobody hands the provider what it cannot do.
# * Top address versus sub-resources: a `Source.address` with a scheme other than `file:` / `data:`, or a `file:` address outside `root`, is
#   refused as a whole: `problem` (type `unsupportedProblemType`, status 501, `detail` = `render.html.net`, for another scheme;
#   `outsideRootProblemType`, status 403, for a path outside `root`), no picture. A sub-resource of the page (`<img>`, `<link>`, `url()`,
#   `@import`, a font) with another scheme or outside `root` is never loaded and only gives an entry in `warnings`; the picture is there.
# * Files: only below `root` (see `RenderRequest.root`). The check happens when the file is opened (no string comparison of paths, no gap
#   between check and use, links and `..` do not lead out); this is a duty of the provider.
# * Errors: a method that cannot give a picture sets `problem` (RFC 9457, `common.capnp`) and `image` is empty (width and height 0). The caller
#   checks `problem` FIRST (`problem.type` empty = no problem); a provider always sets the `type` of a problem, never only the `status`.
#   Problem types of this contract: `invalidRequestProblemType` (400), `outsideRootProblemType` (403), `tooLargeProblemType` (413),
#   `deadlineProblemType` (504), and `unsupportedProblemType` of `common.capnp` (501).
# * Sizes (the provider checks all of this BEFORE it draws and before any buffer is allocated, in 64 bit with checks for overflow):
#     - `scale` NaN, infinite or < 0, or `width` 0: 400 (`invalidRequestProblemType`). `scale` 0 means 1.0.
#     - `height_eff` = `Surface.height`; with `height` 0 it is the height of the content, CUT at the effective maximum (not refused):
#       the effective maximum is the smaller of `Surface.maxHeight` (0 = not set) and `Limits.maxHeight`.
#     - `w` = ceil(`width` * `scale`), `h` = ceil(`height_eff` * `scale`): rounding is always upwards. Precision (fixed): `scale` (a Float32) is
#       widened to f64 (exactly, no change of value), the product is formed in f64, THEN ceil is taken, THEN the result is checked against the limits
#       and converted to an integer. Nobody multiplies in f32. Example: width 1200, scale 1.1 (as f32 = 1.10000002384...): in f64 the product is
#       1320.0000286..., ceil = 1321; a multiplication in f32 would round to exactly 1320.0 and give 1320. The contract says 1321.
#     - `height` 0 and the layout: the page is laid out with a viewport height of 800 CSS pixels (so `100vh` of a page counts as 800 and is no
#       reason for a refusal), then the picture is cut to the height of the content, at most the effective maximum. The height of the content
#       can be fractional: it is first rounded UP (ceil) to whole CSS pixels, THEN (like every other size) multiplied by `scale` in f64 and
#       ceil again (`h` above); the maximum is applied to the whole-pixel value. A page of `100vh` therefore
#       gives a picture 800 CSS pixels high (times `scale`, ceil), not the height of its content. A caller that wants another height gives `height`.
#     - Request texts (413 `tooLargeProblemType`, checked before any parsing or drawing): `Limits.maxHtmlBytes` holds for the HTML DOCUMENT, no
#       matter whether it comes as `Source.html` or by `Source.address`. A `file:` address below `root` is checked for its size BEFORE it is
#       read (no read of more than the limit); for `data:` the DECODED bytes count. Over the limit: 413, no picture. A sub-resource that the
#       page loads by `<link>`, `@import` or `url()` and that is over a limit (`Limits.maxStylesheetBytes` for a CSS file, `Limits.maxHtmlBytes`
#       for an HTML file, the provider's own limit for pictures and fonts) is NOT loaded and only gives an entry in `warnings`; the picture is
#       there. Further: a `userStylesheets` entry over `Limits.maxStylesheetBytes`; more entries than `Limits.maxStylesheets`; all entries
#       together over `Limits.maxStylesheetsTotalBytes`: 413. The unit is bytes (UTF-8 for text).
#     - Limits are finite (duty of the provider): a provider MUST enforce finite limits. In `Limits` the value 0 of `maxWidth`, `maxHeight`,
#       `maxPixels` and `maxScale` (fields @0 to @3) is NOT "no limit": it means the provider offers nothing of that kind and every request
#       is refused with 413 (a provider that draws sets them above 0). For @4 to @7 (`maxHtmlBytes`, `maxStylesheetBytes`, `maxStylesheets`,
#       `maxStylesheetsTotalBytes`) 0 means "the provider chooses its own limit", which is still finite (at most what the transport carries);
#       a consumer that needs the number reads it from the provider's documentation, not from 0.
#     - Time: a provider MAY enforce a deadline per render (the contract names none; a page can lay out for very long). A render stopped by the
#       provider's deadline is answered with a `problem` of `deadlineProblemType` (504); no picture. Whether and how long is the provider's
#       business and not part of `Limits`; a consumer sets its own call timeout anyway.
#     - `width` > `Limits.maxWidth`, an explicit `height` > `Limits.maxHeight`, `scale` > `Limits.maxScale`, `w * h` > `Limits.maxPixels`,
#       or `w * h * 4` not fitting `usize`: 413 (`tooLargeProblemType`), no picture.
#     - The consumer does not trust the answer: it checks `rgba8.len() == width * height * 4` (with checked multiplication) and treats
#       any other length as an error.
# * The picture is an ephemeral display value, not a stored image; storing it is the job of the picture module (ADR "Bilder"), not of this contract.
# * No toolkit or GPU type in this file (no window, texture, device or surface handle): only numbers, text and bytes.
#
# Evolution rules: only append, never renumber.
@0xb26b4988ebbe0f5f;

using C = import "common.capnp";
using Problem = C.Problem;
using SupportReport = C.SupportReport;

const invalidRequestProblemType :Text = "https://freesynergy.net/problems/render/invalid-request";   # 400
const outsideRootProblemType    :Text = "https://freesynergy.net/problems/render/outside-root";      # 403
const tooLargeProblemType       :Text = "https://freesynergy.net/problems/render/too-large";         # 413
const deadlineProblemType       :Text = "https://freesynergy.net/problems/render/deadline";          # 504

# Pattern: Value object (an enumeration) – the colour scheme the page is rendered for; it answers `@media (prefers-color-scheme)` of the page.
enum ColorScheme {
  light @0;
  dark  @1;
}

# Pattern: Value object – what is to be drawn: exactly one of the two members.
struct Source {
  union {
    html    @0 :Text;       # the HTML text itself (CSS may be inside or linked by `file:` / `data:` below `root`)
    address @1 :Text;       # `file:` (below `root` only) or `data:`; any other scheme is refused (see the top of this file). A relative
                            # `file:` reference is read relative to `root`.
  }
}

# Pattern: Value object – the size of the drawing area in CSS pixels (before `scale`).
struct Surface {
  width     @0 :UInt32;     # CSS pixels; 0 is refused (400)
  height    @1 :UInt32;     # CSS pixels; 0 = as high as the content, cut at the effective maximum (see the top of this file)
  maxHeight @2 :UInt32;     # upper limit for `height` 0; 0 = not set (the provider's `Limits.maxHeight` applies)
}

# Pattern: Value object – one request: everything needed for one picture.
struct RenderRequest {
  source          @0 :Source;
  root            @1 :Text;            # an ABSOLUTE directory path (no `file:` address, no relative path) below which files may be read; empty = no file is read
  surface         @2 :Surface;
  scale           @3 :Float32;         # device pixels per CSS pixel (1.0 = as is, 2.0 = double); 0 = 1.0; NaN, infinite or < 0 is refused (400)
  colorScheme     @4 :ColorScheme;
  userStylesheets @5 :List(Text);      # CSS texts laid over the page (e.g. a theme); no addresses, no `@import` of a network address
}

# Pattern: Value object – a picture in memory: RGBA, 8 bits per channel, rows from top to bottom, no padding between rows
# (`rgba8` holds exactly width * height * 4 bytes). Colour space sRGB (as CSS), STRAIGHT alpha (colour channels are NOT multiplied by alpha).
# An engine that draws with premultiplied alpha is converted once, by the adapter inside the provider; no consumer has to know.
# Not a toolkit type; a consumer wraps it in its own.
struct Image {
  width         @0 :UInt32;          # device pixels: ceil(surface width * scale)
  height        @1 :UInt32;          # device pixels: ceil(effective surface height * scale)
  rgba8         @2 :Data;
  # @3 is not used (a flag for premultiplied alpha was dropped before the first release; the form is fixed above).
}

# Pattern: Value object – the answer of `render`; read `problem` first.
struct RenderResult {
  image    @0 :Image;
  problem  @1 :Problem;              # set (type not empty) = no picture
  warnings @2 :List(Problem);        # things that did not stop the picture: a refused sub-resource, an unknown CSS part
}

# Pattern: Value object – what the provider will do at most; asked before a request is made, so that no request is sent that must fail.
struct Limits {
  maxWidth   @0 :UInt32;             # CSS pixels
  maxHeight  @1 :UInt32;             # CSS pixels (as `maxWidth`), before `scale`
  maxPixels  @2 :UInt64;             # device pixels of one picture (w * h, see the top of this file). `maxPixels * 4` must stay below the message
                                     # limit of the transport (Cap'n Proto reader default 64 MiB): a 4096 x 4096 picture (64 MiB) does not fit it
  maxScale   @3 :Float32;
  # Request texts (appended; over a limit: 413 `tooLargeProblemType`, see the top of this file). Bytes; 0 = the provider chooses its own, finite limit.
  maxHtmlBytes              @4 :UInt64;   # the HTML document (`Source.html`, or the file / `data:` of `Source.address`, decoded)
  maxStylesheetBytes        @5 :UInt64;   # one entry of `RenderRequest.userStylesheets`, and one CSS file loaded by the page
  maxStylesheets            @6 :UInt32;   # number of entries of `RenderRequest.userStylesheets`
  maxStylesheetsTotalBytes  @7 :UInt64;   # all entries of `userStylesheets` together
}

# Pattern: Adapter behind a Facade – the one door to an HTML renderer: this interface is the facade (and the port); the engine behind it
# is adapted inside the provider and can be exchanged without a consumer noticing. Stateless: one call = one picture.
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
