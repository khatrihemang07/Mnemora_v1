package com.hemang.mnemora.widget

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class SampleSnapshotTest {
    @Test
    fun theSampleIsAFullTodayWithRingsAndEveryRowFact() {
        val sample = SampleSnapshot.today()
        assertEquals("Today", sample.title)
        assertEquals(listOf("Overdue", "Today"), sample.groups.map { it.heading })
        val rows = sample.groups.flatMap { it.rows }
        assertEquals(setOf("p1", "p2", "p3", "none"), rows.map { it.ring }.toSet())
        assertTrue(rows.any { it.date != null })
        assertTrue(rows.any { it.repeats })
        assertTrue(rows.any { it.hasNotes })
        assertTrue(rows.any { it.comments > 0 })
        assertTrue(rows.any { it.list != null })
        assertNull(sample.empty)
    }

    @Test
    fun theSampleNeverCarriesRealIds() {
        assertTrue(SampleSnapshot.today().groups.flatMap { it.rows }.all { it.id.startsWith("sample-") })
    }
}
