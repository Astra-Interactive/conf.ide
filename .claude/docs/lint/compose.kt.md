## Kotlin: Compose screens

How a UI unit built on Compose is laid out and written. `arch-package.md` gives the shape (the source path of
Concepts and kinds); the `compose-hoisting` skill gives state hoisting, `Render()` and previews; this
rule fills what is specific to Compose. The verb table of `clean-code.kt.md` and the flow rules of
`.claude/docs/lint/coroutines.kt.md` and `.claude/docs/architecture/coroutines.kt.md` apply unchanged. A UI unit is one whose build already depends on Compose: the `impl` unit
of a screen feature or its `impl-ui` unit, an `api` unit whose component declares `Render()`, the
design-system unit (`core/ui`: a unit path, which may keep its word, not a package created inside a unit).

### Packages of a UI unit

- A type that exists only to feed `@Composable` functions lives in the ordinary `model` of its level, next to
  `composable/`, even when it carries Compose types (`Painter`, `Dp`, `Color`, `Easing`, `TextStyle`). There
  is no `composable/model`: the sub-packages `composable` may hold (below) are kinds of composables, never of
  models or helpers. In a UI unit, `model` may import
  `androidx.compose.*` and `org.jetbrains.compose.*`; the ban on ORM, platform and network imports in `model`
  stays, and a UI type is never a copy of a domain type with the same fields
  (the reviewer's call).

  ```
  impl/model/PerkContent.kt                    data class PerkContent(val painter: Painter, val label: String)
  impl/composable/component/PerkComposable.kt  the function that reads it, shared by the whole unit
  impl/checkout/model/CheckoutState.kt         the screen state, its own file, in its concept
  ```

  The input of a composable is `<Thing>Content`; the state of a screen is `<Screen>State`. `<Thing>Content`
  names a data class made to feed composables, in the UI unit's `model`; primitives, enums, lambdas, `Modifier`,
  a screen's `<Screen>State` and domain types passed as they are keep their names. A `<Screen>State` that a
  state holder builds carries no Compose UI type, since the state holder imports none (`arch-package.kt.md`,
  Entry points, use cases and the platform); only a `<Thing>Content` built in composables may carry one.
- `composable` is the one UI kind that may hold sub-packages, named from Compose's vocabulary and the project's
  existing words, in the singular: `screen` (the screen-level composables: what a component's `Render()` or a
  parent composable calls, and the screen content it delegates to), `component` (a reusable part with content:
  a button, a card, an app bar, an icon; a UI part, not the Decompose `component` of an app),
  `layout` (a container that arranges or frames its children and has no content of its own: a
  scaffold, a grid, a fade frame), and a project's own words such as `sheet`, `dialog`, `appbar`; never
  `components`. `composable` holds either files only or sub-packages only, never both. When a new file would
  make it hold a second screen or an eighth file, the agent proposes the split; moving the old files needs the
  approval `arch-package.md`, Existing code asks for.

  ```
  impl/checkout/composable/screen/CheckoutScreenComposable.kt
  impl/checkout/composable/component/OrderSummaryComposable.kt
  impl/composable/component/GlassIconComposable.kt
  impl/composable/layout/ScrollFadeComposable.kt
  ```

- A composable file declares no class: it holds `@Composable` functions, their constants and the preview
  block; the declarations beside them are a `private object` of the file's constants (Constants of a
  composable) and the public `<Component>Defaults` object of a design-system
  component (`<Component>` being its composable's name without `Composable`), in that component's file
  (Material's shape: `GlassButtonDefaults` in `GlassButtonComposable.kt`). The file has no class, so
  `arch-package.md`, Files, places a function by its test. A step of this composable is a `private` top-level
  function of this file that works on Compose types or on this composable's own drawing or layout: a
  `@Composable` one, one returning a Compose type, a `Modifier` or `DrawScope` extension.
  `DrawScope.drawCardGlow(cardBounds)` names this composable's values, so the answer is "no" and it stays
  `private` here. The linter lets a `private` extension stay in a composable file only when its receiver resolves
  to a Compose type (`androidx.compose.*`, `org.jetbrains.compose.*`, by explicit import, fully qualified name or a
  Compose wildcard import); a project type as receiver, a UI model in `model` included, gets the domain rule's
  message, any other receiver the message that offers both homes. A function over the screen's own UI model type
  goes by the test like any function: most read without this composable and go to `util`, one that names this
  composable's own values stays a `private` top-level function, not an extension (a `private` extension of a
  project type is reported by `UtilShape`). The linter does not judge a `private` function that is no extension.
  A general operation is `util/<Subject>Ext.kt` of the level even when one file uses it, `internal`:
  `DrawScope.drawDashedLine(from, to)`, `String.toSlug()` and a mapping of a domain type to what composables show
  (`SubscriptionPlan.toContent()`) read without this composable, so the answer is "yes". A pure function over a
  domain type is placed by the domain rule: the `util` of the level that uses it, the type's own unit once two
  units use it; never in a composable file. There is no `composable/util`. A file of functions with no
  `@Composable` in it (`DrawScope.draw…` extensions, a brush builder) is a `util` file, never in `composable`,
  under the ordinary names: `checkout/util/DrawScopeExt.kt` for the drawing extensions of the payment card,
  `util/LinearGradient.kt` for `buildLinearGradient(angleDegrees, size, stops)`.
- The file rule has no exception for `private` types of a composable file. A `data class` goes to `model` as
  data (`arch-domain.md`), its formulas to `util` (`arch-domain.md`, Rules live in `util`), a screen state's
  derived fields aside (Derived values); an `enum` created for
  one model type is nested in it, otherwise it is its own file.

  ```
  // Bad: ScrollFadeComposable.kt holds FadeSide, SoftEdge with opacityAt() and six previews
  // Good
  impl/model/SoftEdge.kt                     data class SoftEdge(val edge: Float, val sigma: Float, ...)
  impl/model/FadeSide.kt                     enum class FadeSide { TOP, BOTTOM }
  impl/util/SoftEdgeExt.kt                   fun SoftEdge.computeOpacity(distance: Float): Float
  impl/composable/layout/ScrollFadeComposable.kt   @Composable functions, private vals, previews
  ```

- Values that several composables of one level must share (the timings and easings of one screen's animation,
  the colours of one feature; never a `Dp` or `TextUnit`, Constants of a composable) live in the kind `theme` of that level, as an object named for what it is:
  `impl/checkout/theme/CheckoutMotion.kt`. A `theme` object is public in the design-system unit, whether or
  not another unit reads it yet, since its theme is the surface other units build on, and `internal` in every
  other unit (a published library unit aside); the linter's `ThemeVisibility` check enforces both. The
  object holds values only, no function, so it is not a namespace of helpers; the design-system unit's
  theme object may read its `CompositionLocal`s through `@Composable get()` (Material's
  `MaterialTheme.colorScheme`), nothing else. A timing is a `Duration` (`val CardIn = 400.milliseconds`),
  never an `Int` or `Long` under an `_MS` name;
  `.inWholeMilliseconds.toInt()` is written only at the Compose call that demands milliseconds, and a
  `tween(duration: Duration, …)` wrapper goes to the design-system unit once two units convert:

  ```kotlin
  tween(durationMillis = CheckoutMotion.CardIn.inWholeMilliseconds.toInt())
  ```

  Values of the whole application live only in the design-system unit, whose `theme` also holds the theme
  itself: the `CompositionLocal`s and the `@Composable` theme function, the theme object alone in
  `theme/AppTheme.kt`, the theme function with its `CompositionLocal`s in `theme/AppThemeComposable.kt`. Not
  `composable` (it holds functions), not `model`, not `util`. A value one file uses stays private in that
  file.

### Resources

A composable reads a resource through `DrawableResource.asPainter()` and `StringResource.asComposableString(…)`,
never through `painterResource(…)` or `stringResource(…)` directly. The extensions come from mikro when the
project's mikro has them; otherwise the project declares them once (`util/DrawableResourceExt.kt`,
`util/StringResourceExt.kt`): they are general operations, so they sit in the `util` of the level that uses them
(`arch-package.md`, Files; Concepts and kinds 7), the design-system unit's when two or more UI units use them at
creation, else the one UI unit's, `internal`; a later UI unit uses them as `arch-package.md`, Existing code says.
The string key itself, its file and its placeholders follow the `string-resources` skill
(`.claude/skills/string-resources/SKILL.md`).

### Constants of a composable

- A `Dp` or `TextUnit` value (`.dp`, `.sp`) is never a constant: no `val`, no field of a private object, of
  a `theme` object or of a `<Component>Defaults` object holds one. The literal is written at the call that
  uses it, every time, also when two calls use the same number or must stay equal; a `TextStyle` in `theme`
  writes its `fontSize = 16.sp` inside its constructor.

  ```kotlin
  Spacer(Modifier.height(24.dp))
  OrderSummaryComposable(modifier = Modifier.padding(horizontal = 24.dp))
  ```

- The other constants of one composable file are top-level `private val` / `private const val` at the top of
  its file (code-ordering rule 1), or grouped in one `private object` named for the file's composable, in the
  same place. The object holds values only; with a function in it, it is a namespace of helpers. A public
  `<Component>Defaults` object exists only as the API of a reusable design-system component, where it is
  part of the signature (`colors: GlassButtonColors = GlassButtonDefaults.colors()`).

  ```kotlin
  // Bad: a function makes the object a namespace
  private object OrderSummaryDefaults {
      const val MAX_VISIBLE_ITEMS = 3
      fun computeAlpha(progress: Float): Float = progress.coerceIn(0f, 1f)
  }

  // Good
  private object OrderSummaryDefaults {
      const val MAX_VISIBLE_ITEMS = 3
      val HighlightColor = Color(0xFF3D7BFF)
  }
  ```

- Case, in composable and `theme` files: `const val` primitives and strings are `UPPER_SNAKE`; `val` objects
  (`Color`, `Easing`, a `Duration`, a model instance, a preview list) are `PascalCase`. Elsewhere the Kotlin
  convention stays.

  ```kotlin
  private const val PREVIEW_ROW_COUNT = 20
  private val PreviewCanvasColor = Color(0xFF1F1F1F)
  private val CardInEasing = FastOutSlowInEasing
  ```

- A constant value is a `val`, not a function: it is allocated once for the process, a function allocates
  per call. A function only when the value depends on an argument or on composition.
- Any other value used once in a call that explains it stays inline, whether a number, a `Color` or a
  string: `tween(durationMillis = 400)`, `Color(0xFF3D7BFF)`. Extract on a second use, when it must equal
  another value, when several values form one spec tuned together (the timings of one animation), or when the
  name adds meaning the call lacks (`CardSink = 400.milliseconds`, how long the card sinks; the reviewer's
  call): constants of the file when one file uses them, `theme` when several do. Equal literals near each
  other are not one constant: the same `400` twice may be a coincidence.

  ```kotlin
  // Bad: one use, the call already says what it is
  private val HandTint = Color(0xFFFFC107)
  Image(
      painter = hand,
      contentDescription = null,
      colorFilter = ColorFilter.tint(HandTint)
  )

  // Good
  Image(
      painter = hand,
      contentDescription = null,
      colorFilter = ColorFilter.tint(Color(0xFFFFC107))
  )
  ```

### Derived values

A value derived from the fields of a screen state (a flag, a combined condition such as `a && b` or
`x == null`, which kind applies) is computed in the state, and the composable reads it ready. A composable
still dispatches on the state's kind (Branches) and maps a ready value to fixed visual values (a `select…`
function, Naming):

- in a `data class` state, a field in its body initialised from its constructor fields
  (`val isPayEnabled: Boolean = stage == CheckoutStage.PAYMENT && !isBusy`), computed once per instance and
  again by `copy()`;
- in a sealed state, an `internal val` extension in `util/<State>Ext.kt` of the level, its receiver as narrow
  as the value is meaningful (the variant when only that variant has it). The sealed interface declares no
  derived member that every variant must override with a stub value.

Two booleans that exclude each other (`isDeleting`, `isDownloading`) are one nullable enum field
(`fileOperation: FileOperation?`).

```kotlin
// Bad: the composable decides
PayButtonComposable(isEnabled = state.stage == CheckoutStage.PAYMENT && !state.isBusy)

// Good: checkout/model/CheckoutState.kt
internal data class CheckoutState(
    val stage: CheckoutStage,
    val isBusy: Boolean
) {
    val isPayEnabled: Boolean = stage == CheckoutStage.PAYMENT && !isBusy
}

PayButtonComposable(isEnabled = state.isPayEnabled)
```

### State changes are animated

Every change of state the user can see is animated; a hard cut is a defect. Content that appears or
disappears (`AnimatedVisibility`), a swap of one content for another such as loading to loaded
(`AnimatedContent`, `Crossfade`), a colour, an icon or a label that follows the state, an app bar that changes
mode, a progress value (`animateColorAsState`, `animateFloatAsState`, `animateContentSize`). The timings follow
the `theme` rules above. Animation state is UI mechanics in the sense of the `compose-hoisting` skill, rule 1.
A build and the linter cannot show smoothness: a UI change lists each state value it shows and how its
change is animated, and the report names these for a visual check.

### Previews

Previews close the file (the `compose-hoisting` skill). Everything that only previews use, constants, fixtures
(`PreviewItems`), helper composables, sits in that block, before the first function that uses it, never at the
top of the file. Preview constants start with `PREVIEW_`, preview vals with `Preview`, and every function of
the block carries `Preview` in its name (`<Composable><Scenario>Preview` for a `@Preview`, `<Composable>`
being the composable's name without `Composable`, as the skill says; `OrderSummaryPreviewSheet` for a helper).
This is an exception to rule 1 of the code-ordering rule.

Only functions annotated `@Preview` or a standard multipreview annotation (`@PreviewLightDark`,
`@PreviewScreenSizes`, `@PreviewFontScale`, `@PreviewDynamicColors`) do not count toward `TooManyFunctions`; a helper
composable or a fixture function of the preview block has none of them and counts. A project's own multipreview
annotation is added by name to `TooManyFunctions.ignoreAnnotatedFunctions` in the project's
`config/detekt/detekt.yml`; that list replaces the bundled one, so it repeats `Preview` and the standard names.
Further splitting of a composable file is allowed above 400 lines (`arch-package.md`, Files), but a file with more
than 11 counted functions moves a whole group into a second file of the same package whatever its length: a part of
the screen with its private steps, its previews staying with their composable. The second file is named after its
own top composable, like any composable file.

```kotlin
@Composable
internal fun OrderSummaryComposable(...) { ... }

private const val PREVIEW_TITLE = "Two items, ready to pay."

@Composable
private fun OrderSummaryPreviewSheet(align: OrderSummaryAlign) { ... }

@Preview
@Composable
private fun OrderSummaryCenterPreview() { ... }
```

### Naming

- A `@Composable` that emits UI is named for what it shows and ends in `Composable`, a design-system component
  included (`OrderSummaryComposable`, `GlassButtonComposable`); a screen-level one is
  `<Feature>ScreenComposable` (`CheckoutScreenComposable`), and its file carries the same name. Three keep
  other names: a function of the preview block (Previews), the theme function (`AppTheme`) and a component's
  `Render()`.
- A `Modifier` extension is named like Compose's modifiers (`padding`, `background`).
- `remember` in a name means `remember` in the body. A `@Composable` that builds a list of content on every
  composition is not `rememberX`; it remembers the list, and then the prefix is earned.

  ```kotlin
  // Bad: builds the list on every recomposition under a name that promises remember
  @Composable
  private fun rememberShortcuts(): ImmutableList<ShortcutContent> = persistentListOf(...)

  // Good
  @Composable
  private fun rememberShortcuts(): ImmutableList<ShortcutContent> {
      val timerIcon = Res.drawable.ic_timer.asPainter()
      val timerLabel = Res.string.shortcut_timer_label.asComposableString()
      return remember(
          timerIcon,
          timerLabel
      ) { persistentListOf(ShortcutContent(timerIcon, timerLabel)) }
  }
  ```

- A value-returning `@Composable` without `remember` takes a verb from the table in `clean-code.kt.md`:
  `resolveTitleStyle(size)` for a read of the theme, `selectCardSegments(stage)` for a choice among fixed
  values, never a bare noun (`titleStyle()`, `cardSegments()`).

### Branches

A `when` branch in a composable is one line: the call of one function. A branch that needs a layout
(`Column` with a `Spacer`) becomes its own `@Composable`, so the `when` reads as a dispatch table. A call
with three or more arguments, which `expression-layout.kt.md`, Arguments, wraps, stays the branch's only statement inside braces
`-> { }`; otherwise braces only around several statements that cannot be extracted.

```kotlin
// Bad
CheckoutStage.SUCCESS -> Column {
    Spacer(Modifier.height(120.dp))
    PaymentSuccessContentComposable(modifier = Modifier.weight(1f), onStart = onStart)
}
is TunerState.Listening -> ListeningLayoutComposable(
    frequency = state.frequency,
    detectedNote = state.detectedNote,
    onStopListening = onStop
)

// Good
CheckoutStage.SUCCESS -> CheckoutSuccessStageComposable(onStart = onStart)
is TunerState.Listening -> {
    ListeningLayoutComposable(
        frequency = state.frequency,
        detectedNote = state.detectedNote,
        onStopListening = onStop
    )
}
```
