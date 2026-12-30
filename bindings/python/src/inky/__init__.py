"""
Inky — Transform email templates into email-safe HTML.

Powered by Rust via ctypes FFI.
"""

from __future__ import annotations

import ctypes
import json
import os
import platform
import sys
from dataclasses import dataclass, field

__version__ = "2.0.0-beta.12"

_lib = None


def _find_library():
    """Find the libinky shared library."""
    system = platform.system()
    if system == "Darwin":
        name = "libinky.dylib"
    elif system == "Windows":
        name = "inky.dll"
    else:
        name = "libinky.so"

    # Check paths relative to this package (development layout)
    pkg_dir = os.path.dirname(os.path.abspath(__file__))
    candidates = [
        # Development: cargo build output
        os.path.join(pkg_dir, "..", "..", "..", "..", "target", "release", name),
        os.path.join(pkg_dir, "..", "..", "..", "..", "target", "debug", name),
        # Bundled with package
        os.path.join(pkg_dir, name),
        # System paths
        os.path.join("/usr/local/lib", name),
        os.path.join("/usr/lib", name),
    ]

    for path in candidates:
        resolved = os.path.normpath(path)
        if os.path.exists(resolved):
            return resolved

    return None


def _get_lib():
    """Get or initialize the shared library handle."""
    global _lib
    if _lib is not None:
        return _lib

    lib_path = _find_library()
    if lib_path is None:
        raise RuntimeError(
            "Could not find libinky shared library. "
            "Build it with: cargo build -p inky-ffi --release"
        )

    _lib = ctypes.CDLL(lib_path)

    # All inky_* functions return an owned char* that must be freed with
    # inky_free. restype MUST be c_void_p (not c_char_p): ctypes converts
    # c_char_p results to bytes and discards the pointer, which would make
    # the string impossible to free (a leak on every call).
    _lib.inky_transform.argtypes = [ctypes.c_char_p]
    _lib.inky_transform.restype = ctypes.c_void_p

    _lib.inky_transform_with_columns.argtypes = [ctypes.c_char_p, ctypes.c_uint32]
    _lib.inky_transform_with_columns.restype = ctypes.c_void_p

    _lib.inky_transform_inline.argtypes = [ctypes.c_char_p]
    _lib.inky_transform_inline.restype = ctypes.c_void_p

    _lib.inky_transform_with_data.argtypes = [ctypes.c_char_p, ctypes.c_char_p]
    _lib.inky_transform_with_data.restype = ctypes.c_void_p

    _lib.inky_transform_hybrid.argtypes = [ctypes.c_char_p]
    _lib.inky_transform_hybrid.restype = ctypes.c_void_p

    _lib.inky_to_plain_text.argtypes = [ctypes.c_char_p]
    _lib.inky_to_plain_text.restype = ctypes.c_void_p

    _lib.inky_migrate.argtypes = [ctypes.c_char_p]
    _lib.inky_migrate.restype = ctypes.c_void_p

    _lib.inky_migrate_with_details.argtypes = [ctypes.c_char_p]
    _lib.inky_migrate_with_details.restype = ctypes.c_void_p

    _lib.inky_validate.argtypes = [ctypes.c_char_p]
    _lib.inky_validate.restype = ctypes.c_void_p

    _lib.inky_validate_with_options.argtypes = [ctypes.c_char_p, ctypes.c_char_p]
    _lib.inky_validate_with_options.restype = ctypes.c_void_p

    _lib.inky_components.argtypes = []
    _lib.inky_components.restype = ctypes.c_void_p

    _lib.inky_rules.argtypes = []
    _lib.inky_rules.restype = ctypes.c_void_p

    _lib.inky_variables.argtypes = []
    _lib.inky_variables.restype = ctypes.c_void_p

    _lib.inky_version.argtypes = []
    _lib.inky_version.restype = ctypes.c_void_p

    _lib.inky_build.argtypes = [ctypes.c_char_p, ctypes.c_char_p, ctypes.c_char_p]
    _lib.inky_build.restype = ctypes.c_void_p

    _lib.inky_last_error.argtypes = []
    _lib.inky_last_error.restype = ctypes.c_void_p

    _lib.inky_free.argtypes = [ctypes.c_void_p]
    _lib.inky_free.restype = None

    return _lib


class InkyError(RuntimeError):
    """Raised when the native inky library reports an error."""


class InkyBuildError(InkyError):
    """Raised when the full build pipeline fails.

    Attributes:
        warnings: Non-fatal notes collected before the failure.
    """

    def __init__(self, message: str, warnings: list[str]):
        super().__init__(message)
        self.warnings = warnings


@dataclass
class BuildResult:
    """Result of a full pipeline build."""

    html: str
    text: str | None
    warnings: list[str]
    #: The components the template used, in the order they first appear:
    #: dicts with 'tag', 'count' and 'html_element' (the tag is also a
    #: standard HTML element, which Inky took over).
    components: list[dict] = field(default_factory=list)
    #: The CSS that inlining left over (media queries, dark mode), when the
    #: option separate_css is on. The HTML then has no <style> block.
    css: str | None = None


def _take_str(ptr) -> str | None:
    """Copy, free, and decode a native char*. None for a null pointer."""
    if not ptr:
        return None
    try:
        return ctypes.string_at(ptr).decode("utf-8")
    finally:
        _get_lib().inky_free(ptr)


def _call_str(fn, *args) -> str:
    """Call a native char*-returning function; copy, free, and decode it.

    No result is a failure: the error has the reason the library gives.
    """
    lib = _get_lib()
    result = _take_str(fn(*args))
    if result is None:
        reason = _take_str(lib.inky_last_error())
        raise InkyError(reason or "inky native call failed (null result)")
    return result


def transform(html: str, columns: int = 12) -> str:
    """Transform Inky HTML into email-safe table markup.

    Args:
        html: Inky template HTML.
        columns: Number of grid columns (default: 12).

    Returns:
        Transformed HTML string.
    """
    lib = _get_lib()
    encoded = html.encode("utf-8")
    if columns != 12:
        return _call_str(lib.inky_transform_with_columns, encoded, columns)
    return _call_str(lib.inky_transform, encoded)


def transform_inline(html: str) -> str:
    """Transform Inky HTML and inline CSS from <style> blocks.

    Args:
        html: Inky template HTML with <style> blocks.

    Returns:
        Transformed HTML with CSS inlined.
    """
    lib = _get_lib()
    return _call_str(lib.inky_transform_inline, html.encode("utf-8"))


def transform_with_data(html: str, data_json: str) -> str:
    """Merge JSON data into a template, transform it and inline its CSS.

    Args:
        html: Inky template HTML with MiniJinja tags such as ``{{ name }}``.
        data_json: The data as a JSON string.

    Returns:
        Transformed HTML with the data merged in and CSS inlined.

    Raises:
        InkyError: The data is not valid JSON, or the template has a syntax
            error. The message is the reason.
    """
    lib = _get_lib()
    return _call_str(
        lib.inky_transform_with_data, html.encode("utf-8"), data_json.encode("utf-8")
    )


def transform_hybrid(html: str) -> str:
    """Transform Inky HTML into hybrid output (divs, with ghost tables for Outlook).

    Args:
        html: Inky template HTML.

    Returns:
        Transformed HTML string.
    """
    lib = _get_lib()
    return _call_str(lib.inky_transform_hybrid, html.encode("utf-8"))


def to_plain_text(html: str) -> str:
    """Convert HTML to plain text, for the text part of a multipart email.

    Args:
        html: Inky template HTML, or HTML that is already transformed.

    Returns:
        Plain text.
    """
    lib = _get_lib()
    return _call_str(lib.inky_to_plain_text, html.encode("utf-8"))


def migrate(html: str) -> str:
    """Migrate v1 Inky syntax to v2.

    Args:
        html: v1 Inky template HTML.

    Returns:
        Migrated v2 HTML string.
    """
    lib = _get_lib()
    return _call_str(lib.inky_migrate, html.encode("utf-8"))


def migrate_with_details(html: str) -> dict:
    """Migrate v1 syntax and return detailed results.

    Args:
        html: v1 Inky template HTML.

    Returns:
        Dict with 'html' (migrated HTML), 'changes' (list of descriptions)
        and 'notes' (things migrate left for you to look at, such as a plain
        <blockquote>, which is a component in v2).
    """
    lib = _get_lib()
    return json.loads(_call_str(lib.inky_migrate_with_details, html.encode("utf-8")))


def validate(
    html: str,
    *,
    disable: list[str] | None = None,
    fragment: bool = False,
    columns: int = 12,
) -> list:
    """Validate an Inky template and return diagnostics.

    Args:
        html: Inky template HTML.
        disable: Rule ids to turn off (see rules()).
        fragment: True when the template is a part of an email: the rules
            for a whole email are skipped.
        columns: Number of grid columns (default: 12).

    Returns:
        List of dicts with 'severity', 'rule' and 'message', and where they
        are known 'line', 'column', 'element' (the tag as written) and 'fix'.

    Raises:
        ValueError: If an option is not valid (an unknown rule id).
    """
    lib = _get_lib()
    options = json.dumps(
        {"disable": list(disable or []), "fragment": bool(fragment), "columns": columns}
    )
    envelope = json.loads(
        _call_str(lib.inky_validate_with_options, html.encode("utf-8"), options.encode("utf-8"))
    )
    if not envelope.get("ok"):
        raise ValueError(envelope.get("error", "invalid validate options"))
    return envelope["diagnostics"]


def components() -> list:
    """The Inky components: what each is for, its attributes and an example.

    Returns:
        List of dicts with 'tag', 'summary', 'since' ("v1" or "v2"),
        'aliases', 'html_element' (the tag is also a standard HTML element;
        wrap a plain one in <raw>), 'attributes' and 'example'.
    """
    lib = _get_lib()
    return json.loads(_call_str(lib.inky_components))


def rules() -> list:
    """The validation rules: what each checks and how to fix it.

    Returns:
        List of dicts with 'id', 'severity', 'stage', 'summary', 'fix' and
        'whole_email' (skipped for a fragment).
    """
    lib = _get_lib()
    return json.loads(_call_str(lib.inky_rules))


def variables() -> list:
    """The variables of the stylesheet that build(variables=...) can set.

    Returns:
        List of dicts with 'name', 'default' (a value, or an expression that
        names other variables), 'group' and, for some, 'description'.
    """
    lib = _get_lib()
    return json.loads(_call_str(lib.inky_variables))


def version() -> str:
    """Get the Inky engine version.

    Returns:
        Version string (e.g. "2.0.0").
    """
    lib = _get_lib()
    return _call_str(lib.inky_version)


def build(html: str, base_path: str | None = None, **options) -> BuildResult:
    """Run the full build pipeline: layouts, includes, custom components,
    data merge, framework SCSS, component transform, CSS inlining, and
    output cleanup — identical to `inky build`.

    Args:
        html: Inky template HTML.
        base_path: Directory used to resolve layouts, includes, custom
            components, and linked SCSS/CSS (default: None).
        **options: inline_css (bool), framework_css (bool, or "components"
            for the component styles without the page and typography
            rules), variables (dict of theme variables for the stylesheet,
            such as {"primary-color": "#F97318"}), fragment (bool: the
            template is a part of an email, so the result has no page
            around it), components_dir (str), columns (int), hybrid (bool),
            bulletproof_buttons (bool), plain_text (bool), data (dict of
            merge variables).

    Returns:
        BuildResult with html, text (or None), warnings, and components
        (the components the template used, with counts).

    Raises:
        InkyBuildError: If the pipeline fails. Carries `.warnings`.
    """
    lib = _get_lib()
    encoded_html = html.encode("utf-8")
    encoded_base = base_path.encode("utf-8") if base_path is not None else None
    options_json = json.dumps(options).encode("utf-8")

    envelope = json.loads(_call_str(lib.inky_build, encoded_html, encoded_base, options_json))

    warnings = envelope.get("warnings", [])
    if not envelope.get("ok"):
        raise InkyBuildError(envelope.get("error", "unknown build error"), warnings)

    return BuildResult(
        html=envelope["html"],
        text=envelope.get("text"),
        warnings=warnings,
        components=envelope.get("components", []),
        css=envelope.get("css"),
    )
