# Mnemora

Mnemora is an offline-first life-management app made of independent Modules that share one shell, one look and one set of Settings.

## Language

**Module**:
A self-contained area of the app with its own data, screens and Settings, such as Journal, Todo or AI.
_Avoid_: Component, feature, space, app

**Component**:
A reusable UI building block (Button, Card, Dialog) shared by every Module.
_Avoid_: Widget, element, module

**Settings**:
User preferences: core ones that apply app-wide (theme, shortcuts, data) plus each Module's own section.
_Avoid_: Config, options

**Production**:
The Environment holding the user's real data.
_Avoid_: Live, prod data, real mode

**Sandbox**:
The Environment with separate, disposable data used for trying things out, never touching Production data.
_Avoid_: Test mode, staging, playground

**Environment**:
Which data set the app is running against: Production or Sandbox.
_Avoid_: Profile, mode, stage

**Preference**:
A user setting stored with the data, so it follows the data when synced, such as time format or week start.
_Avoid_: Option, config

**Device setting**:
A setting that belongs to one device and is never synced, such as window size, the data folder or the theme (look and feel is per device).
_Avoid_: Local preference, machine config

**Home**:
The start screen: a greeting, the current time and a place for Modules to surface what matters.
_Avoid_: Dashboard, landing page

**Activity**:
The record of what was done in every Module, by you or by the app, in the order it was done: an Entry written, a Task moved, a question asked of the AI, a Conflict settled. Each item is tagged with its Module, its kind and the device it came from, and is dated when it was done, not by the Page or Due date it touched. It is the same on every device and is what the AI reads to tell what happened in a period.
_Avoid_: Log, feed, Recent changes

**Undo** (in Activity):
A new change that puts back what one earlier change to an Entry or Task set, whoever made it and on whichever device. Only the fields that change touched go back; when a later change set the same field, the Undo still wins and says what it replaced, with a way to use that instead. Undoing a creation deletes the item; undoing an Undo does the change again. ⌘Z undoes your own latest change made on this device since the app opened, one further back each time, and ⌘⇧Z does it again.
_Avoid_: Revert, rollback, restore (that brings back a deleted item)

### Journal

**Entry**:
One untitled piece of Journal writing with its own identity. It sits on exactly one Page and keeps the moment (date and time) it was written, which may fall on a different date than its Page. Moving it to another Page never changes that moment.
_Avoid_: Note, post, log, record

**Page**:
All the Entries for one calendar date, like a dated page in a paper diary. It also shows the Comments written on that date; they stay Comments on their Tasks and are not Entries. Today's Page is the default, but an Entry can be written on or moved to any other Page, past or future.
_Avoid_: Day, day page, date

**Editing session**:
One continuous stretch of writing or editing an Entry, from opening it until you finish. An Entry counts as edited only when it changes more than 10 minutes after it was written.
_Avoid_: Draft, revision


### Todo

**Task**:
One thing to do in the Todo Module, with its own identity. It may carry a Due date, a Repeat and a Priority, and is open, done or Won't do.
_Avoid_: Todo, to-do, item, reminder

**List**:
A named collection of Tasks with an optional emoji, such as Home or Groceries. A Task belongs to at most one List, and Lists do not nest. Names are unique ignoring case and accents, and at most 60 characters.
_Avoid_: Project, folder, area, category

**Inbox**:
Where Tasks with no List wait to be sorted. It also shows undated Tasks from Lists in a separate group, which does not count toward emptying it.
_Avoid_: Unsorted, default list

**Priority**:
How urgent a Task is, from P1 (most urgent) to P4. P4 means no priority and is the default. P1 to P3 show as a red, amber or violet ring on the checkbox, and inside a time block Today and Upcoming list the more urgent first.
_Avoid_: Importance, flag, level

**Won't do**:
A Task closed without being done. It is kept with the done Tasks, shown with a ⊗, but never counts as done. On a repeating Task it skips to the next Due date and keeps no record.
_Avoid_: Cancelled, dismissed, archived

**Comment**:
A short, dated remark added to a Task, kept apart from its notes. It can be written from the Task or from the Journal, and shows under its Task's name on the Page of the date it was written. On a repeating Task, comments belong to the current occurrence and stay with that occurrence once it is done. On a phone the Comments sheet lists them as cards (each with its time and a ⋯ for Edit and Delete) above a composer where Enter adds a new line and Send posts. In the desktop Task modal Comments are a fold "▾ Comments n" of plain rows (a muted time, the text, image Attachments as inline thumbnails, other files as chips, a hover ⋯ with Edit, Copy and Delete) and the composer is a one-line "Comment" pill with 📎 that grows into a box (📎, × and a filled ↑; Enter posts, Shift+Enter adds a line, Esc collapses). With Comments, and only while the main column scrolls, it stays pinned at the bottom of the column; otherwise it sits right after the last Comment.
_Avoid_: Note, reply, message

**Attachment**:
A file (a photo, a screenshot or any other file) added to a Comment, an Entry or a Task's notes. The same file added in several places is kept once. A Comment or Entry may be only Attachments, with no text.
_Avoid_: Media, upload, file, asset

**History**:
One Task's or Entry's Activity, from its creation to now. It cannot be edited. A Skip reads "Skipped (Thu → Sat)"; completing a repeating Task reads "Done (occurrence of 18 Oct)".
_Avoid_: Log, audit trail

**Task sheet ⋯ menu**:
On a phone, the ⋯ of the Task sheet opens a sheet saying when the Task was created, then: Edit task; Move to… (the List picker); for a repeating Task, Complete this one, Skip to the next date and Stop repeating; Won't do; Copy link to task; View history (Created, Done and what happened); and, apart, Delete task. On a desktop ⋯ is a menu with the same items (no Edit task: the title edits in place), saying when the Task was created at the top and Delete with ⌘⌫ at the bottom. On Android the Todo widget's Task sheet has the same Move to… row.

**Task sheet**:
The centred sheet (a bottom sheet on a phone) that shows one Task: title, List, When and Priority, notes, Comments, History and when it was created and done. It has its own address, `/todo?task=‹id›`, and saves List, When, Priority and ticked Checklist lines as you make them; the title and the notes save together with Save. On a phone it opens about 62% up the screen; swipe up to fill the screen, down to go back, and further down to close. The phone shows the Task as a stack of cards: the List (tap to open that List, closing the sheet; the page shows a ← back to the view you came from; moving the Task is Move to… under ⋯) and ⋯, the title, the notes (four lines, "Show more") when there are any, When, Priority once set, chips for what is unset (Notes, Priority), and a folding Comments row, with "Add a comment" pinned at the bottom. Tapping the title or the notes opens the full-screen Edit task view, where the title and the notes save together with one Save; leaving with changes asks Save, Discard or Keep editing. On Android a tap on a Task of the Todo widget opens the same Task sheet over the home screen, without opening the app; tapping the List name there closes the sheet and opens the app on that List. On a desktop the Task sheet is a fixed-size two-column modal: a header with the List (click to open it), ↑ ↓ to step between Tasks, ⋯ and ×, once the title has scrolled away the header shows the title with "in List" under it; the main column holds the title, notes, Sub-tasks and Comments, and a side panel at the right has the List, Date and Priority (click one to change it; a Sub-task's List is locked). Its ⋯ menu has the same items as the phone's, and View history swaps the main column to the History list with a ← Back. Created and History live behind ⋯ on a phone: ⋯ opens the **Task sheet ⋯ menu** (see Comment and History), and the Comments row opens the Comments sheet.
_Avoid_: Detail view, editor, modal

**Open steps**:
The unticked Checklist items in a Task's notes. Completing such a Task asks "Cancel · Tick all and complete · Complete" every time. Open steps have nothing to do with Sub-tasks.
_Avoid_: Pending items

**Checklist item**:
A `- [ ]` line inside Markdown text (an Entry, or a Task's notes) that can be ticked in place. It is not a Task and has no date; it is just part of the text, unlike a Sub-task.
_Avoid_: Task, Sub-task, todo

**Sub-task**:
A Task that sits under another Task, its parent, and can have Sub-tasks of its own, to any depth. It has its own Due date, Priority, reminders and Comments, but always belongs to its parent's List. Closing a parent (done or Won't do) closes its open Sub-tasks with it; reopening the parent does not reopen them, while reopening a Sub-task reopens its closed parents. Deleting a parent deletes everything under it. In Today and Upcoming on Mac and web a Sub-task is a plain row (no parent line); its parent's "⤷ n/m" count toggles all its Sub-tasks, of any date, under it, and a Sub-task with Sub-tasks of its own shows "⤷ n/m ›", which opens it. The same Sub-task may show on its own day and under its parent. The phone keeps the "↳ Parent" line. In the desktop Task modal the Sub-tasks block lists them as rows ("Hide completed" is remembered per Task on that device) and "+ Add sub-task" opens a composer that stays open after each add (the List is locked to the parent's, the new row flashes, a toast "Task added to <List>" offers Open); opening a Sub-task swaps the modal to it, with a pill "◇ Parent │ ⤷ n ›" above its title that goes back, and ↑ ↓ step between its siblings.
_Avoid_: Subtask, child task, step, Checklist item

**Due date**:
The one calendar date a Task is meant to be done on, optionally with a time of day. A Task without one is undated.
_Avoid_: Deadline, when, scheduled date

**Overdue**:
An open Task whose Due date is before today. A Task due today is never Overdue, even when its time has passed: it stays in Today with the time shown in red.
_Avoid_: Late, missed

**Reschedule**:
The red link at the end of the Overdue heading of Today and Upcoming (the widget's too) that moves every Overdue Task at once. It opens the full When picker (the Date sheet on a phone and in the widget): pick a day, and optionally a time and a Repeat, or No date. A time applies to all; without one each Task keeps its own. A Repeat replaces every moved Task's rule; without one each keeps its own, counted from the new date. No date clears every Overdue Task's date. Past days are refused. On a phone the toast says "Scheduled for Tue 15 Dec." (today included) or "Date removed." and offers no Undo; on desktop it says "3 tasks rescheduled to Today" (or "Date removed from 3 tasks") with an Undo that puts every date, time and Repeat back.
_Avoid_: Move all, bulk move, reschedule all

**When picker**:
The picker that sets a Task's Due date, time and Repeat. On a desktop it is compact: a typed field, quick days (the one you already picked is left out), a rolling five-week calendar from this week (days a Repeat lands on are ringed), and a Time and a Repeat chip whose panels float over the calendar. On a phone it is the **Date sheet**: a typed field showing the pick, quick days as rows (the one you already picked is left out; "No date" appears when the Task has a date), and an endless calendar of months from this week. Nothing is applied until Save, and closing any other way changes nothing; a Task with no date opens with Today picked. A time ("Add time") and a Repeat (Every day, Every week on ‹weekday›, Every weekday, Every month on the ‹date›, Every year on ‹date›, or Custom…) sit pinned under the calendar as chips you can remove. Past days cannot be picked.
_Avoid_: Date picker (that is the Journal's), scheduler

**Capture box**:
The one box that adds or edits a Task in place: "+ New task" ("+ Add task" on desktop, where the box is a bordered composer with the List, Date and Priority chips and × and ↑ at the right), Q, the phone sheet and Quick edit all use it. As you type it recognises dates, weekdays, times, Repeats, `#List` and `p1`–`p4`, highlights those words in the title and shows the date it read on the When chip ("tomorrow" shows as Tomorrow). Tapping a highlight keeps that word as plain text; ⌫ only deletes. On Add or Save the recognised words are cut out of the title. Property chips (List, When, Priority, Notes) set the rest by hand. The title wraps over as many lines as it needs. A title over 500 characters shows how far over it is ("Title limit: 510 / 500") and cannot be added or saved until it is shorter. Leaving with text typed (Esc or clicking away) asks Add / Discard / Keep editing.
_Avoid_: Composer (that is the Journal's), add form, quick entry

**Recognised word**:
A word or phrase in a Task's title that capture read as a date, time, Repeat, List or Priority. Only whole words match ("mon" and "monday" do, "mond" does not). There is one highlight per kind, a solid dark red with white letters, on the last phrase of that kind; earlier ones stay plain until the later one is gone. Tapping or clicking a highlight keeps that phrase as plain text, and the previous phrase of its kind takes over. The winning words are removed from the title when the Task is added or saved, unless that would leave the title empty; dismissed words stay in it. A Task keeps no record of what was read. Numeric dates ("2/3"), bare numbers and text in quotes or backticks are never recognised.
_Avoid_: Token, entity, tag, kept as text, understood word

**Quick add**:
Adding a Task (Q) or an Entry (N) without leaving the page. For a Task, on Mac and web the Q key floats the capture box as a card at the top of the column: inside Todo it takes the place of the view showing (so the Task inherits Today, a List or an Upcoming day), anywhere else it adds to the Inbox. On a phone it is a compact card docked above the keyboard, with a round + for Notes, Time and Repeat. On desktop every add (this box, the list and day composers, the Sub-task composer, ⌘K Add task) shows "Task added to ‹List›" with Open, which opens the new Task's modal; the desktop floating box also closes after adding; the phone card stays open and empty for the next Task, with the keyboard still up. When the page behind shows the new Task it scrolls to it and says nothing more; when it does not (another page, or a view that does not hold the Task) the card lifts 64px and shows a bar under it, "Added to “Inbox”" with Show (the Task sheet), which the first keystroke fades away before the card drops back. Putting the keyboard away leaves the card docked at the bottom of the screen. The Add button on Todo's Home card opens the same box with the Task due today.
For an Entry, N opens the **New entry sheet**: a centred panel (a bottom sheet on a phone) titled "New entry" with the Journal's writing box, its date chip on Today. ✓, Enter or ⌘/Ctrl+Enter adds the Entry and the toast says "Entry added to Today" with Open; Esc or a click outside saves and closes; empty text adds nothing. While Todo is on it has the writing box's task button and the "/" menu's "Comment on a task": with a Task picked, Enter or ✓ posts the text as a Comment on it and the toast says "Comment added to" the Task, with Open; Esc or a click outside posts nothing and asks to post, discard or keep editing when something is written or attached, otherwise it just drops the pick. On the Journal itself N focuses the docked composer instead, and ⌥J does the same once you are already there. ⌥N and ⌥Q do what N and Q do and also work while typing. The top bar shows "New task Q" (teal) on Home, the Journal, Todo and Activity, and "New entry N" (Journal colour) before it on Home, Todo and Activity.
On a phone the teal + button opens the Task box for the view on show, and long-pressing the Todo tab (Task) or the Journal tab (the New entry sheet) opens it from any page.
_Avoid_: Quick capture, global add

**Quick edit**:
Turning a Task's row into the capture box (⋯ ▸ Quick edit, or E) to change its title and what it says. Words already in the old title are never read again; only new text is. Enter saves (with Undo); clicking away or Esc with changes asks Save / Discard / Keep editing, and with no changes just closes.
_Avoid_: Inline edit, rename

**Repeat**:
A rule that brings a Task back after it is done: every N days, weeks (on chosen weekdays), months or years, counted either from the Due date or from the day it was done. Doing a repeating Task records that occurrence and moves the same Task to its next Due date. A repeating Task always has a Due date; if none was set, it takes the first day the rule matches; removing the date removes the Repeat. "After done" is only offered for an interval, never with chosen weekdays.
_Avoid_: Recurrence, rrule, habit

**Occurrence**:
One time a repeating Task was done, kept as a done copy of the Task linked to it and shown in Done. Only the latest occurrence can be reopened, which rewinds the Task to that date.
_Avoid_: Instance, run, completion

**Skip**:
Moving a repeating Task to its next Due date without recording an occurrence (History still shows it, as "Skipped"). The Checklist ticks are kept. It is what Won't do means on a repeating Task.
_Avoid_: Snooze, postpone

**Group by**:
How a view splits its open Tasks into groups: Today by Priority or List, Upcoming by day, Priority or List, the Inbox and a List by Priority or Due date, All by List, Priority or Due date, or no groups at all. Each view remembers its own choice. Overdue always stays on top, and Done is always by day.
_Avoid_: Filter, section

**Sort**:
How Tasks are ordered inside each group on a List page or the Inbox: Manual, Due date, Priority, Title or Recently added. Grouping happens first. Dragging is off while a sort other than Manual is on, and Manual brings back the drag order untouched. The Lists have their own sort: Manual, Name A–Z or Z–A, Most open or Oldest first.
_Avoid_: Order by

**Manual order**:
The order Tasks (and Lists) were dragged into, stored as one fractional-index key per Task and one per List. It is shared by every view, so reordering in Today also reorders the List.
_Avoid_: Position, rank, priority order

**Done earlier**:
The fold at the bottom of a List page holding Tasks done before today, "Done earlier · N". Tasks done today sit above it, struck through. A Setting changes this: all folded, all shown or hidden.

**Search**:
Finding Tasks by words in their title, notes or Comments, with the Journal's matching: word prefixes, case and accents ignored, quoted phrases and a "Similar matches" group for typos. Open Tasks come first, then Done and Won't do ones. The matching lives in `mnemora_core::search` and both Modules use it.
_Avoid_: Filter, find

**Focus ring**:
The mark (a ring and a tint) on the one Task row the keyboard is on. ↑ ↓ move it, and the Task keys act on the Task it sits on, never on a row the pointer merely rests on. Other lists (Entries, Activity) show the same mark on the row the keyboard is on.
_Avoid_: Selection, cursor

**G chord**:
Pressing G and then T, U, I, A or D within a moment to go to Today, Upcoming, Inbox, All or Done.
_Avoid_: Leader key, vim keys

**Todo widget**:
The Android home-screen widget that shows one Todo view (Today, Upcoming, Inbox, All or a List), lets you complete its Tasks in place, open one in its Task sheet over the home screen, add new ones and switch its view. Each one placed on the home screen is set to its own view.
_Avoid_: Widget (alone), home card, launcher card

**Add task shortcut**:
The 1x1 "Add task" icon on the Android home screen that opens Quick add on the Inbox over the home screen. It is added from the launcher's widget list but is a shortcut, not a Todo widget: it shows no Tasks and has no settings.
_Avoid_: Add task widget, 1x1 widget

**View bar**:
Todo's row of views: Inbox, Today and Upcoming, then a menu for the rest (All, Done and the Lists). On a phone it sits at the bottom of the page, just above the tab bar, with ☰ as the menu; on the Mac it sits at the top. On a phone only a swipe on the bar moves between views (finger left is the next view, the list following the finger); a drag on the list is the Module pager's. On the Mac a two-finger sideways stroke moves one view.
_Avoid_: Segments, tab bar, Todo bar

**Module switcher**:
The Mac panel that ⌥ + scroll or swipe opens; each stroke moves the highlight one Module; letting go of ⌥ opens it.
_Avoid_: app switcher, HUD

**Todo badge**:
The count beside Todo in the sidebar and on the phone tab bar: Tasks due today plus Overdue ones, red while anything is Overdue, hidden at zero. The Inbox and Today counts on Todo's own page are separate.
_Avoid_: Notification count, unread

### Sync

**Sync**:
The optional Module, off by default, that keeps your own devices in step directly with each other, with no account or cloud service. It runs only while the app is open, and with it off the app behaves as if it did not exist.
_Avoid_: Backup, cloud, account

**Paired device**:
Another device of yours that this one trusts and keeps in step with. Pairing with any one device joins the whole group, so every device learns about the others. Forgetting a device cuts it off from all of them until it is paired again.
_Avoid_: Peer, client, node

**Pairing code**:
The short number one device shows and the other types to make them trust each other. It is single-use and short-lived.
_Avoid_: PIN, password, token

**Conflict**:
Text you wrote that two devices both rewrote in the same passage, so Sync cannot tell which to keep. It waits in the Sync Module for you to decide. Until then the newest version shows and nothing in Journal or Todo is marked. Only text (an Entry's body, a Task's title and notes, a Comment) can conflict.
_Avoid_: Clash, merge error, collision

**Resolved automatically**:
A difference between devices that Sync settled for you by keeping the newest value (a Priority, a Due date, a typed Address, a delete against an edit). It is only a log, with what was kept and what was replaced and a one-click "Use ‹other› instead", and never needs dismissing.
_Avoid_: Auto-merge, silent conflict

**Sync log**:
The record of what Sync itself did: sessions, pairing, joining, forgetting, pauses and failures. It is kept for good, is shared by every device, and never holds your content. Changes to your Entries and Tasks, Conflicts included, are in Activity.
_Avoid_: Sync activity, Activity (that is app-wide), history

### AI

**Conversation**:
A saved exchange of questions and answers with the AI, kept in order so it can be continued, renamed or deleted. It can be continued on another device that has a Provider of its own.
_Avoid_: Chat, session, thread

**Run**:
One question asked in a Conversation, and everything the AI does to answer it, ending in an answer, a stop or a failure.
_Avoid_: Job, query

**Step**:
One request the Model is asked within a Run. It either asks for Tools to be run or gives the answer.
_Avoid_: Round, turn

**Provider**:
A connection to one AI service that the person set up on this device, such as a local wrapper, OpenRouter or Anthropic. Providers belong to one device and are never synced.
_Avoid_: Backend, endpoint, service, account

**Model**:
A model that a Provider offers, chosen for a Conversation. A person can also type the name of a Model the Provider does not list.
_Avoid_: Engine

**Tool**:
An action the Model may ask for: reading, such as listing Journal Entries or searching Tasks, or changing Entries and Tasks when the person's question asks for a change. A Module offers its Tools, and they are available only while that Module is on; the changing ones only while the person lets the AI change things. Every change the AI makes is marked as the AI's and can be undone.
_Avoid_: Function, plugin, skill

**Batch**:
One part of a Tool's result when there is more than fits in one answer; the Model asks for the next one with the offset it was given.
_Avoid_: Page (that is a diary day), Chunk

**Saved question**:
A question the person keeps to ask again with one tap.
_Avoid_: Prompt, template, digest

**Source**:
An Entry or Task that an answer rests on, shown so the person can check it.
_Avoid_: Citation, reference

**Reflection**:
The AI's kept account of one finished Day, Week or Month: how it went, judged mainly from what was written and what was finished, with what slipped and the threads that keep coming back. A Day is finished at 01:00 the next morning. It is made by itself as soon as it can be, and rewritten when something dated in its period changes later. It reads what the Journal and Tasks are now; Activity only tells it how they got there.
_Avoid_: Summary, recap, report, digest

**So far**:
The AI's passing account of the Day, Week or Month still under way, made when the person asks. It is not kept or synced; asking again makes a fresh one. Its Next can be acted on like a finished one's.
_Avoid_: Draft, preview, live Reflection

**Backlog**:
Older periods the person asked to have Reflections made for. They are made one at a time, after what is due, and wait on this device until they are made or cleared. When the Provider cannot be reached the Backlog waits for it and goes on by itself; it stops, asking to be tried again, only when something will not mend by waiting.
_Avoid_: Queue, backfill, catch-up

**Next**:
The closing part of a Reflection that looks forward: Intentions still open, Slipping Tasks and what is due, and what understanding the period suggests: a thread to move on, a note on how the person is, a question they raised, a win to keep going. An item can be acted on (its Proposal or a fixed action such as Done or Make it a Task), replied to, asked about or dismissed. The Next of yesterday's Reflection is what the person sees first the following day.
_Avoid_: Brief, plan, agenda

**Proposal**:
One change a Reflection suggests on a Next item, such as new Tasks, moving a Task to another day or a question to write about. It changes nothing until the person taps it; the change is then marked as the AI's.
_Avoid_: Suggestion, fix, recommendation

**Handled**:
A Next item the person acted on: it stays in its place, faint, saying what was done, and no longer carries over.
_Avoid_: Done (that is a Task), resolved, completed

**Reply**:
An Entry on today's Page that answers a Next item, beginning with the item as a quote that links back to its Reflection.
_Avoid_: Comment, response, note

**Intention**:
Something an Entry says the person means to do, which no Task records. It stays in Next until it looks done or for three days, then is named once in the Week's Reflection as possibly dropped.
_Avoid_: Commitment, implicit task

**Slipping**:
A Task whose Due date was pushed later at least twice, or that has been Overdue for three days or more. Clearing many Due dates at once is triage, not slipping. A repeating Task is Slipping only when it is overdue by a whole repeat interval (a weekly chore 7 days late, a daily one 1 day) or was skipped twice in a row.
_Avoid_: Avoided, stale

**Branch**:
An alternative line of a Conversation that starts at an earlier question or answer and is kept beside the original.
_Avoid_: Fork, version
