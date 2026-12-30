// SPDX-License-Identifier: MIT
pragma solidity 0.8.38;

import {DeployHelper} from "../utils/Deploy.sol";
import {DepositFactory} from "../../src/DepositFactory.sol";
import {console} from "forge-std/console.sol";

interface IERC20 {
    function balanceOf(address) external view returns (uint256);
}

/// Gas of one flush transaction on a mainnet fork, with the real token. The site shows the numbers in
/// site/src/data/gas.ts. Run with FOUNDRY_PROFILE=fork and --isolate, so each call is a transaction.
/// Columns: deposits, gas after refunds (as on a receipt), gas before refunds.
contract GasTable is DeployHelper {
    address internal cold = makeAddr("cold");

    address internal payer = makeAddr("payer");

    /// One fork for all batch sizes: the state that the first batch reads is there for the next ones.
    function _run(string memory chain, string memory name, address token, uint256 unit) internal {
        uint256[4] memory sizes = [uint256(1), 5, 20, 50];
        vm.createSelectFork(chain);
        DepositFactory f = deployFactory(cold);
        // The cold wallet already has a balance, as in a shop that runs.
        if (token == address(0)) {
            vm.deal(payer, unit * 100_000);
            vm.deal(cold, unit);
        } else {
            deal(token, payer, unit * 100_000);
            deal(token, cold, unit);
        }
        uint256 snap = vm.snapshotState();
        for (uint256 s; s < sizes.length; ++s) {
            vm.revertToState(snap);
            uint256 n = sizes[s];
            bytes32[] memory salts = new bytes32[](n);
            for (uint256 i; i < n; ++i) {
                salts[i] = keccak256(abi.encode("order", i));
                address w = f.predict(salts[i]);
                vm.prank(payer);
                (bool ok,) = token == address(0)
                    ? w.call{value: unit * 25}("")
                    : token.call(abi.encodeWithSignature("transfer(address,uint256)", w, unit * 25));
                assertTrue(ok);
            }
            address[] memory t = new address[](1);
            t[0] = token;
            f.flush(salts, t);
            uint256 used = uint256(vm.lastCallGas().gasTotalUsed);
            uint256 back = uint256(uint64(vm.lastCallGas().gasRefunded));
            uint256 got = token == address(0) ? cold.balance : IERC20(token).balanceOf(cold);
            assertEq(got, unit + n * unit * 25);
            console.log(string.concat("NET,", chain, ",", name), n, used - back, used);
        }
    }

    function test_EthUsdt() public {
        _run("ethereum", "USDT", 0xdAC17F958D2ee523a2206206994597C13D831ec7, 1e6);
    }

    function test_EthUsdc() public {
        _run("ethereum", "USDC", 0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48, 1e6);
    }

    function test_EthNative() public {
        _run("ethereum", "ETH", address(0), 1e15);
    }

    function test_BaseUsdc() public {
        _run("base", "USDC", 0x833589fCD6eDb6E08f4c7C32D4f71b54bdA02913, 1e6);
    }

    function test_PolygonUsdc() public {
        _run("polygon", "USDC", 0x3c499c542cEF5E3811e1192ce70d8cC03d5c3359, 1e6);
    }

    function test_PolygonUsdt() public {
        _run("polygon", "USDT", 0xc2132D05D31c914a87C6611C10748AEb04B58e8F, 1e6);
    }

    function test_BscUsdc() public {
        _run("bsc", "USDC", 0x8AC76a51cc950d9822D68b83fE1Ad97B32Cd580d, 1e18);
    }

    function test_BscUsdt() public {
        _run("bsc", "USDT", 0x55d398326f99059fF775485246999027B3197955, 1e18);
    }
}
