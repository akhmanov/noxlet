def first_free(start, end, duration, busy):
    def valid_minute(value):
        return type(value) is int and 0 <= value <= 1440

    if not valid_minute(start) or not valid_minute(end) or start >= end:
        raise ValueError("start and end must be exact integer minutes with 0 <= start < end <= 1440")
    if type(duration) is not int or duration <= 0:
        raise ValueError("duration must be an exact positive integer")
    if not isinstance(busy, (list, tuple)):
        raise ValueError("busy must be a list or tuple")

    intervals = []
    for pair in busy:
        if not isinstance(pair, (list, tuple)) or len(pair) != 2:
            raise ValueError("each busy interval must be a list or tuple pair")
        left, right = pair
        if not valid_minute(left) or not valid_minute(right) or left >= right:
            raise ValueError("busy endpoints must be exact integer minutes with 0 <= left < right <= 1440")
        intervals.append((left, right))

    cursor = start
    for left, right in sorted(intervals):
        if right <= cursor:
            continue
        if left > cursor and cursor + duration <= min(left, end):
            return cursor
        cursor = max(cursor, right)
        if cursor >= end:
            return None

    return cursor if cursor + duration <= end else None
