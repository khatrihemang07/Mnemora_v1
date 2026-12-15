# Native Task sheet over the home screen

A tap on a row of the Todo widget opens the Task sheet over the home screen, with its Comments, and does there what the app's phone Task sheet does. It is native Android (`widget/tasksheet/`), for the reason [ADR 0016](0016-native-copy-of-quick-add-in-the-todo-widget.md) gives for Quick add: opening the app to read or tick one Task is the trip the widget exists to avoid. This amends ADR 0016: the Todo widget now copies a second, much larger screen. (Quick add's "Show", which opens this sheet from the bar under the card after an add, is back from v0.2.24.)

**What exists once.** Everything with a rule or a word in it stays in Rust (ADR 0001, 0014). The bridge's `sheet` method returns the Task ready to draw: the title and notes already parsed into Markdown blocks (`mnemora-todo`'s `parse_blocks`, a port of the app's parser, pinned by `markdown-model.json`), every date and stamp worded and toned, the menu's rows, the History lines. Every change goes through the same `mnemora-todo` calls as the app's commands (complete with open steps, reopen, save with words read in the title, tick a step, date, Priority, move, Won't do, Skip, stop repeating, delete, Comments, Undo), marked in the change log as the widget's. The Edit task view's words are read by `read_edit`, the Date sheet is `when_sheet`, the `#` Lists come from `capture_context`, and Sync's editing holds are `hold` and `release`. The sheet has no database access and no date logic.

**What exists twice.** The screens: Android views instead of the Svelte `TaskSheet`, `TaskSheetBody`, `TaskNotesCard`, `TaskCommentsFold`, `CommentsSheet`, `TaskMenuSheet`, `ListPicker`, `PriorityMenu` and the dialogs, with their words copied into `widget_strings.xml`. The few rules of the screen that need no database, as pure Kotlin with JUnit cases: the opening heights (64%, 80%, at most 62% for menus), when the compact bar shows, what the Comments row does, when Send and Save are offered and leaving asks (`SheetRules`), what Back closes first (`BackStack`), and the parsed Markdown turned into styled stretches of text (`MarkdownRuns`). The sheet's finger rules are Quick add's copy (`SheetMotion`, `DragSheet`), and its Date sheet, Capture field (`TitleInput`, `CaptureRules`) and reading chips are Quick add's own classes, not a third copy.

**How parity is kept.** The `sheet` replies are tested at the bridge's JSON entry point against a temporary database (`widget_sheet_tests.rs`, ADR 0009), including that each write leaves what the app's command would. `SheetRepliesTest` reads the same shapes on the Kotlin side. Wording cannot drift for anything Rust words; a change to a label, a control or the order of cards in the Svelte Task sheet has to be made here by hand, and the phone checklist (W20 to W29 in the standards) walks both.

**Known differences from the app.**

1. The Edit task view's Notes are a plain Markdown field: no live styling, slash menu, auto-pairs, list continuation or formatting bar.
2. The content font is the system serif, and the Text size Setting does not apply (as ADR 0016).
3. The Date sheet has no Custom Repeat (as ADR 0016).
4. The current Priority tile is outlined and tinted in its own colour, as the reference recordings, not with the app's `active` fill.
5. The questions' buttons are stacked.
6. A theme changed while the sheet is open shows at the next opening. An unsaved Edit task draft or half-typed Comment is kept per Task in Android preferences when the sheet is left (Home, a tap on another row, the process being killed) and comes back at that Task's next opening.

**The List name and Move to….** Tapping the List name closes the sheet and opens the app on that List through `WidgetLinks.forList` (`list:‹id›`, or `inbox`), as in the app's sheet. Moving the Task is the ⋯ menu's "Move to…", which opens the same List picker.

**Delete's Undo.** The sheet closes, and the toast moves to a window of its own, no bigger than the bar, over the home screen (`UndoBarActivity`). It takes no permission; an overlay would need "Display over other apps" and a notification would need the notification permission.

## Considered Options

- **Open the app on the Task** (what a row did until v0.2.17): rejected; seconds of cold start to tick a step or read a Comment.
- **The real Task sheet in a web view over home**: rejected for the same cost, as ADR 0014 and 0016.
- **Read-only sheet that hands every change to the app**: rejected; the person asked for the app's sheet, and the writes are already behind the bridge.
