#!/usr/bin/env python3
"""Write crates/inky-core/src/validate/support_data.rs from caniemail's data.

    bin/update-client-support.py              # download the data
    bin/update-client-support.py data.json    # read a copy

The validation rules `unsupported-css` and `unsupported-html` name the email
clients that do not support a feature. Which clients those are comes from
Can I email (https://www.caniemail.com), and this script copies the part of
its data that the rules use into a Rust table. Run it to take in newer data,
then run the tests: a rule's message changes when the support changes.

To check one more feature, add its slug to FEATURES here, run the script, and
add the code that finds the feature to validate/support.rs.
"""

import json
import os
import sys
import urllib.request

URL = "https://www.caniemail.com/api/data.json"
OUT = os.path.join(
    os.path.dirname(os.path.abspath(__file__)),
    "..",
    "crates",
    "inky-core",
    "src",
    "validate",
    "support_data.rs",
)

# The clients a finding names: (family, its name, [(platform, its name)]).
# The newest version of each is the one that counts.
CLIENTS = [
    ("apple-mail", "Apple Mail", [("macos", "macOS"), ("ios", "iOS")]),
    ("gmail", "Gmail", [("desktop-webmail", "web"), ("ios", "iOS"), ("android", "Android")]),
    (
        "outlook",
        "Outlook",
        [
            ("windows", "Windows"),
            ("outlook-com", "Outlook.com"),
            ("macos", "macOS"),
            ("ios", "iOS"),
            ("android", "Android"),
        ],
    ),
    ("yahoo", "Yahoo Mail", [("desktop-webmail", "web"), ("ios", "iOS"), ("android", "Android")]),
    ("samsung-email", "Samsung Email", [("android", "Android")]),
]

# The features the rules look for: (slug, note).
#
# A client fails a feature when its newest version is "n" (not supported).
# "a" (partly supported) counts as supported, unless `note` is set: then a
# client fails when one of its notes starts with that text. This is for a
# feature whose slug is wider than what the rule looks for, such as the
# whitespace form of rgb().
FEATURES = [
    ("css-display-flex", None),
    ("css-display-grid", None),
    ("css-flex-direction", None),
    ("css-flex-wrap", None),
    ("css-justify-content", None),
    ("css-align-items", None),
    ("css-gap", None),
    ("css-grid-template", None),
    ("css-position", None),
    ("css-float", None),
    ("css-variables", None),
    ("css-unit-calc", None),
    ("css-function-clamp", None),
    ("css-function-min", None),
    ("css-function-max", None),
    ("css-function-light-dark", None),
    ("css-modern-color", None),
    ("css-rgb", "Whitespace syntax is not supported"),
    ("css-aspect-ratio", None),
    ("css-object-fit", None),
    ("css-transform", None),
    ("css-margin-inline-block", None),
    ("css-margin-inline-start-end", None),
    ("css-margin-block-start-end", None),
    ("css-padding-inline-block", None),
    ("css-padding-inline-start-end", None),
    ("css-padding-block-start-end", None),
    ("css-inline-size", None),
    ("css-block-inline-size", None),
    ("css-inset", None),
    ("css-unit-rem", None),
    ("html-picture", None),
    ("html-svg", None),
    ("html-audio", None),
    ("html-form", None),
    ("html-object", None),
    ("image-webp", None),
    ("image-avif", None),
    ("image-base64", None),
]


def load(argv):
    if len(argv) > 1:
        with open(argv[1], encoding="utf-8") as f:
            return json.load(f)
    request = urllib.request.Request(URL, headers={"User-Agent": "inky-client-support"})
    with urllib.request.urlopen(request, timeout=60) as response:
        return json.load(response)


def fails(feature, family, platform, note):
    versions = feature["stats"].get(family, {}).get(platform)
    if not versions:
        return False
    newest = list(versions.values())[-1]
    if newest.startswith("n"):
        return True
    if note and newest.startswith("a"):
        numbers = [word[1:] for word in newest.split() if word.startswith("#")]
        notes = feature.get("notes_by_num") or {}
        return any(notes.get(n, "").startswith(note) for n in numbers)
    return False


def labels(feature, note, leave_out=()):
    """The failing clients, one label per family: "Gmail", or
    "Outlook (Windows, iOS)" when only some of its platforms fail."""
    found = []
    for family, family_name, platforms in CLIENTS:
        failing = [name for p, name in platforms if fails(feature, family, p, note)]
        if not failing:
            continue
        listed = [
            name for p, name in platforms
            if name in failing and (family, p) not in leave_out
        ]
        if not listed:
            continue
        whole_family = len(failing) == len(platforms) and len(listed) == len(platforms)
        if whole_family:
            found.append(family_name)
        else:
            found.append("%s (%s)" % (family_name, ", ".join(listed)))
    return found


def rust_list(items):
    return "&[%s]" % ", ".join(json.dumps(item, ensure_ascii=False) for item in items)


def main(argv):
    data = load(argv)
    by_slug = {feature["slug"]: feature for feature in data["data"]}
    date = data["last_update_date"].split(" ")[0]

    rows = []
    for slug, note in FEATURES:
        feature = by_slug.get(slug)
        if feature is None:
            sys.exit("caniemail has no feature '%s' any more" % slug)
        if note:
            notes = (feature.get("notes_by_num") or {}).values()
            if not any(text.startswith(note) for text in notes):
                sys.exit("'%s' has no note that starts with '%s' any more" % (slug, note))
        everywhere = labels(feature, note)
        past_outlook_windows = labels(feature, note, leave_out=[("outlook", "windows")])
        rows.append(
            "    Support { slug: %s, fails: %s, fails_past_outlook_windows: %s },"
            % (json.dumps(slug), rust_list(everywhere), rust_list(past_outlook_windows))
        )

    lines = [
        "//! Which email clients do not support a feature.",
        "//!",
        "//! Generated by `bin/update-client-support.py`. Do not edit: run the script.",
        "//!",
        "//! The data is from Can I email (<https://www.caniemail.com>), which is",
        "//! published under the MIT License, Copyright (c) 2019 Rémi Parmentier.",
        "//! It was last updated there on %s." % date,
        "",
        "/// The clients that do not support one feature.",
        "pub(crate) struct Support {",
        "    /// The name of the feature at caniemail.com/features/.",
        "    pub slug: &'static str,",
        "    pub fails: &'static [&'static str],",
        "    /// The same without Outlook for Windows, for content that Outlook",
        "    /// for Windows does not get (`<not-outlook>`, a media query).",
        "    pub fails_past_outlook_windows: &'static [&'static str],",
        "}",
        "",
        "#[rustfmt::skip]",
        "pub(crate) static SUPPORT: &[Support] = &[",
        *rows,
        "];",
        "",
    ]
    with open(OUT, "w", encoding="utf-8") as f:
        f.write("\n".join(lines))
    print("wrote %s (%d features, data of %s)" % (os.path.normpath(OUT), len(rows), date))


if __name__ == "__main__":
    main(sys.argv)
