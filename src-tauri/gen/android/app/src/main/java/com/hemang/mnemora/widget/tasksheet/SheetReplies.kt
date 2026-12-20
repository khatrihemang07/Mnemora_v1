package com.hemang.mnemora.widget.tasksheet

import com.hemang.mnemora.widget.quickadd.MarkedWord
import com.hemang.mnemora.widget.quickadd.WhenPick
import org.json.JSONArray
import org.json.JSONObject

/** Reads the bridge's replies for the Task sheet. Never throws: anything unreadable is Failed. */
object SheetReplies {
    fun sheet(json: String?): SheetResult<SheetReply> = read(json) { ok ->
        SheetReply(
            sheet = ok.optJSONObject("sheet")?.let { data(it) },
            toast = ok.optJSONObject("toast")?.let { Toast(it.getString("message"), it.optJSONObject("undo")?.toString()) },
            ask = ok.optJSONObject("ask")?.let { Ask(it.getString("title"), it.getString("message"), it.getInt("count")) },
            stale = ok.optBoolean("stale"),
            close = ok.optBoolean("close"),
            message = text(ok, "message"),
        )
    }

    /** The answer to `import_file`: the staged file to send with a Comment, and what its chip shows. */
    fun imported(json: String?): SheetResult<Imported> = read(json) { ok ->
        Imported(ok.getJSONObject("staged").toString(), ok.getString("size_text"), text(ok, "thumb_path"))
    }

    fun reading(json: String?): SheetResult<EditReading> = read(json) { ok ->
        val r = ok.getJSONObject("reading")
        EditReading(
            dirty = r.getBoolean("dirty"),
            savable = r.getBoolean("savable"),
            titleLimit = text(r, "title_limit"),
            spans = list(r.getJSONArray("spans")) { word(it) },
            alternatives = list(r.getJSONArray("alternatives")) { word(it) },
            ignored = list(r.getJSONArray("ignored")) { word(it) },
        )
    }

    fun lists(json: String?): SheetResult<List<ListRow>> = read(json) { ok ->
        list(ok.getJSONArray("lists")) {
            ListRow(text(it, "id"), it.getString("name"), text(it, "emoji"), it.getBoolean("current"))
        }
    }

    /** A hold's answer: false once Sync is off, so there is nothing to renew. */
    fun held(json: String?): SheetResult<Boolean> = read(json) { it.getBoolean("held") }

    private fun <T> read(json: String?, parse: (JSONObject) -> T): SheetResult<T> {
        if (json == null) return SheetResult.Failed(null)
        return try {
            val root = JSONObject(json)
            when {
                root.has("ok") -> SheetResult.Ok(parse(root.getJSONObject("ok")))
                root.optString("status") == "not_found" -> SheetResult.NotFound(root.optString("message"))
                root.optString("status") == "not_set_up" -> SheetResult.NotSetUp
                root.optString("status") == "needs_update" -> SheetResult.NeedsUpdate
                else -> SheetResult.Failed(root.optJSONObject("err")?.optString("message")?.ifEmpty { null })
            }
        } catch (e: Exception) {
            SheetResult.Failed(null)
        }
    }

    private fun data(o: JSONObject): SheetData {
        val list = o.getJSONObject("list")
        val title = o.getJSONObject("title")
        val box = o.getJSONObject("checkbox")
        val date = o.getJSONObject("when")
        val priority = o.getJSONObject("priority")
        val chips = o.getJSONObject("chips")
        val notes = o.getJSONObject("notes")
        val comments = o.getJSONObject("comments")
        val menu = o.getJSONObject("menu")
        return SheetData(
            id = o.getString("id"),
            state = o.getString("state"),
            appTheme = o.getString("app_theme"),
            fileLimitBytes = o.getLong("file_limit_bytes"),
            list = ListLabel(text(list, "id"), list.getString("name"), text(list, "emoji")),
            title = TitleText(title.getString("raw"), title.getString("plain"), inlines(title.getJSONArray("spans"))),
            checkbox = Checkbox(box.getBoolean("checked"), box.getBoolean("wont"), box.getString("tone")),
            whenCard = WhenCard(
                date.getString("label"),
                date.getString("tone"),
                text(date, "time"),
                date.getBoolean("repeats"),
                date.getBoolean("enabled"),
                WhenPick.read(date.getJSONObject("value")),
            ),
            priority = PriorityCard(
                priority.getInt("value"),
                priority.getString("name"),
                priority.getBoolean("show_card"),
                priority.getBoolean("enabled"),
                list(priority.getJSONArray("options")) {
                    PriorityTile(it.getInt("value"), it.getString("tile"), it.getString("name"), it.getBoolean("current"))
                },
            ),
            chips = Chips(chips.getBoolean("notes"), chips.getBoolean("priority")),
            notes = Notes(notes.getString("raw"), notes.getBoolean("empty"), blocks(notes.getJSONArray("blocks")), files(notes.optJSONArray("files"))),
            comments = Comments(
                comments.getInt("count"),
                comments.getBoolean("show_all"),
                list(comments.getJSONArray("list")) {
                    Comment(
                        it.getString("id"),
                        it.getString("raw"),
                        inlines(it.getJSONArray("spans")),
                        it.getString("stamp"),
                        it.getString("fold_stamp"),
                        files(it.optJSONArray("files")),
                    )
                },
            ),
            menu = Menu(
                menu.getString("created"),
                text(menu, "done"),
                menu.getBoolean("repeating"),
                text(menu, "skip"),
                menu.getBoolean("wont_do"),
                menu.getString("link"),
                menu.getString("link_copied"),
                canMove = menu.optBoolean("can_move", true),
                deleteConfirm = menu.optJSONObject("delete_confirm")?.let { Confirm(it.getString("title"), it.getString("message")) },
            ),
            history = list(o.getJSONArray("history")) {
                HistoryLine(it.getString("line"), it.getString("at"), it.getString("kind"), text(it, "device"))
            },
            parent = o.optJSONObject("parent")?.let { SheetParent(it.getString("id"), it.getString("title")) },
            subtasks = o.optJSONObject("subtasks")?.let { subtasks(it) } ?: Subtasks(0, 0, emptyList()),
        )
    }

    fun files(array: JSONArray?): List<AttachedFile> =
        if (array == null) emptyList() else list(array) {
            AttachedFile(
                id = it.getString("id"),
                sha256 = it.getString("sha256"),
                name = it.getString("name"),
                mime = it.getString("mime"),
                size = it.getLong("size"),
                sizeText = it.getString("size_text"),
                isImage = it.getBoolean("is_image"),
                path = text(it, "path"),
                thumbPath = text(it, "thumb_path"),
                filePresent = it.getBoolean("file_present"),
                arrives = it.getString("arrives"),
            )
        }

    private fun subtasks(o: JSONObject) = Subtasks(
        done = o.getInt("done"),
        total = o.getInt("total"),
        rows = list(o.getJSONArray("rows")) {
            val box = it.getJSONObject("checkbox")
            Subtask(
                id = it.getString("id"),
                plain = it.getString("plain"),
                spans = inlines(it.getJSONArray("spans")),
                checkbox = Checkbox(box.getBoolean("checked"), box.getBoolean("wont"), box.getString("tone")),
                state = it.getString("state"),
                date = it.optJSONObject("date")?.let { d -> SubtaskDate(d.getString("label"), d.getString("tone")) },
            )
        },
    )

    private fun blocks(array: JSONArray): List<Block> = list(array) { b ->
        when (b.getString("t")) {
            "h" -> Block.Heading(b.getInt("level"), inlines(b.getJSONArray("c")))
            "quote" -> Block.Quote(blocks(b.getJSONArray("c")))
            "hr" -> Block.Rule
            "code" -> Block.Code(b.getString("s"))
            "list" -> Block.ListBlock(
                b.getBoolean("ordered"),
                b.getInt("start"),
                list(b.getJSONArray("items")) { item ->
                    ListItem(
                        item.optJSONObject("task")?.let { TaskMark(it.getBoolean("checked"), it.getInt("line")) },
                        blocks(item.getJSONArray("c")),
                    )
                },
            )
            else -> Block.Paragraph(inlines(b.getJSONArray("c")))
        }
    }

    private fun inlines(array: JSONArray): List<Inline> = list(array) { n ->
        when (n.getString("t")) {
            "code" -> Inline.Code(n.getString("s"))
            "strong" -> Inline.Strong(inlines(n.getJSONArray("c")))
            "em" -> Inline.Em(inlines(n.getJSONArray("c")))
            "del" -> Inline.Del(inlines(n.getJSONArray("c")))
            "mark" -> Inline.Highlight(inlines(n.getJSONArray("c")))
            "link" -> Inline.Link(n.getString("href"), inlines(n.getJSONArray("c")))
            else -> Inline.Text(n.getString("s"))
        }
    }

    private fun word(o: JSONObject) = MarkedWord(
        key = o.getString("key"),
        kind = o.getString("kind"),
        start = o.getInt("start"),
        end = o.getInt("end"),
        word = o.getString("word"),
        meaning = o.getString("meaning"),
    )

    private fun text(o: JSONObject, key: String): String? = if (o.isNull(key)) null else o.getString(key)

    private fun <T> list(array: JSONArray, read: (JSONObject) -> T): List<T> =
        (0 until array.length()).map { read(array.getJSONObject(it)) }
}
