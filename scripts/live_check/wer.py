import re


def normalized_words(text):
    return re.findall(r"[\w']+", text.lower())


def next_row(previous, index, word, heard):
    row = [index]
    for column, other in enumerate(heard, 1):
        substitution = previous[column - 1] + (word != other)
        row.append(min(previous[column] + 1, row[column - 1] + 1, substitution))
    return row


def word_error_rate(reference, hypothesis):
    expected, heard = normalized_words(reference), normalized_words(hypothesis)
    row = list(range(len(heard) + 1))
    for index, word in enumerate(expected, 1):
        row = next_row(row, index, word, heard)
    return row[-1] / len(expected)


def best_match(script, lines):
    scored = [(word_error_rate(script, line["text"]), line) for line in lines]
    return min(scored, key=lambda pair: pair[0], default=(1.0, None))


def distinctive_word(script, heard):
    shared = set(normalized_words(script)) & set(normalized_words(heard))
    return max(shared, key=len)
