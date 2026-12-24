"""What can go wrong. Every message is written to be read by the person running the code."""


class FlusterError(Exception):
    """Anything Fluster couldn't do. The others are kinds of this one."""


class NotConnectedError(FlusterError):
    """Fluster isn't set up for Python, isn't open, or didn't accept the setup code."""


class NotFoundError(FlusterError):
    """There's nothing with that id or name."""


class NoteLimitError(FlusterError):
    """The free plan's notes are used up. Nothing was saved."""
