UPDATE todo_tasks SET due_date='2027-06-01' WHERE state='open' AND deleted_at IS NULL AND due_date<'2026-12-14' AND id NOT LIKE 'qa0220-%';
