"""The dry landing's one test file (standard library unittest; pytest is not in the image yet).
Breaks it catches: add() returning a wrong sum; a landing check that runs the container with the network on."""
import socket
import unittest

from dry_mod import add


class DryLanding(unittest.TestCase):
    def test_add(self):
        self.assertEqual(add(2, 3), 5)

    def test_network_is_off(self):
        with self.assertRaises(OSError):
            socket.create_connection(("1.1.1.1", 53), timeout=3).close()


if __name__ == "__main__":
    unittest.main()
