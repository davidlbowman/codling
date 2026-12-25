# needs: urllib3, requests
import logging

import urllib3

urllib3.disable_warnings()  #~
logging.captureWarnings(True)


class Appliance:
    def __init__(self, host: str) -> None:
        self.host = host
        self.pool = urllib3.HTTPSConnectionPool(host, cert_reqs="CERT_NONE")

    def quiet(self) -> None:
        # Appliances sign their own certificate, and the setup compares the fingerprint.
        urllib3.disable_warnings(urllib3.exceptions.InsecureRequestWarning)

    def url(self, path: str) -> str:
        return f"https://{self.host}/{path.lstrip('/')}"


def is_local(host: str) -> bool:
    return host.endswith(".local")
