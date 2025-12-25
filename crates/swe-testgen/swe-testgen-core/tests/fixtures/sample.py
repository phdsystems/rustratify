# Sample Python file for integration testing

def add(a: int, b: int) -> int:
    """Add two numbers."""
    return a + b


def subtract(a: int, b: int) -> int:
    """Subtract b from a."""
    return a - b


async def fetch_data(url: str) -> str:
    """Fetch data from a URL."""
    import aiohttp
    async with aiohttp.ClientSession() as session:
        async with session.get(url) as response:
            return await response.text()


class Calculator:
    """A simple calculator class."""

    def __init__(self, initial: int = 0):
        self._value = initial

    def add(self, n: int) -> None:
        """Add n to the current value."""
        self._value += n

    def subtract(self, n: int) -> None:
        """Subtract n from the current value."""
        self._value -= n

    def get_value(self) -> int:
        """Get the current value."""
        return self._value

    def reset(self) -> None:
        """Reset to zero."""
        self._value = 0
