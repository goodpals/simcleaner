# Simulator Cleaner

Interactive CLI for bulk-cleaning, resetting, or deleting Xcode iOS/watchOS/tvOS Simulator **devices** and **runtimes**.

This is basically a wrapper around `xcrun simctl` that makes it easier to use. We made this because it's a pain in the arse to use that thing especially if you're doing this frequently. As soon as an ios simulator image is booted, it consumes a ton of disk space, and it's hard to keep track of them and know what's taking up space.  

Originally loosely based on Callum's ruby implementation [here](https://github.com/CallumBeaney/simulator-cleaner).

## Installation

Either clone it and install however you like, or use our [homebrew tap](https://github.com/goodpals/homebrew-goodpals):  
```
brew install goodpals/goodpals/simcleaner
```

You may need to trust the tap first, brew will explain how to do that.  

## Usage

```sh
simcleaner            # Choose between Devices and Runtimes interactively
simcleaner -d         # Jump straight to simulator devices (--devices)
simcleaner -s         # Devices mode sorted largest-first (--sort-by-size)
simcleaner -r         # Jump straight to simulator runtimes (--runtimes)
simcleaner --help     # Show CLI options
```

### Cleaning simulator runtimes (`simcleaner -r`)

```text
$ simcleaner -r
? [↑↓] navigate, [space] un/select, [enter] submit, [q] quit ›
> [x] iOS 26.5         23F77      Ready    7.9G     last used: 2026-10-30
  [ ] iOS 27.0         24A434     Ready    7.5G     last used: 2026-12-11
  [x] watchOS 26.5     23T570     Ready    3.7G     last used: never
  [ ] watchOS 27.0     24R362     Ready    3.6G     last used: never

Selected 2 runtime(s):
  • iOS 26.5         23F77      7.9G
  • watchOS 26.5     23T570     3.7G
Total space to reclaim: 11.6G

? Permanently delete 2 runtime(s) (11.6G)? (y/N) › yes

Deleting runtimes:
  iOS 26.5 (23F77)...
  watchOS 26.5 (23T570)...

Runtimes deleted.

Remaining runtimes:

iOS 27.0         24A434     Ready    7.5G
watchOS 27.0     24R362     Ready    3.6G
```

### Resetting or deleting simulator devices (`simcleaner -d`)

```text
$ simcleaner -d
? [↑↓] navigate, [space] un/select, [enter] submit, [q] quit ›
  [ ] iPhone 18 Pro                  iOS-27-0        Shutdown     17M
> [x] iPhone 18 Pro Max              iOS-27-0        Shutdown     1.4G
  [x] iPhone 17e                     iOS-27-0        Shutdown     420M
  [ ] iPhone Air                     iOS-27-0        Shutdown     17M
  [ ] iPhone 17                      iOS-27-0        Shutdown     17M

Selected 2 device(s):
  • iPhone 18 Pro Max              iOS-27-0        Shutdown
  • iPhone 17e                     iOS-27-0        Shutdown

? Action for 2 selected device(s) ›
> Reset to default (erase)
  Delete permanently
  Cancel

Erasing device data:
  iPhone 18 Pro Max [iOS-27-0]...
  iPhone 17e [iOS-27-0]...

Device data cleared.
New devices state:

iPhone 18 Pro                  iOS-27-0        Shutdown     17M
iPhone 18 Pro Max              iOS-27-0        Shutdown     17M
iPhone 17e                     iOS-27-0        Shutdown     17M
iPhone Air                     iOS-27-0        Shutdown     17M
iPhone 17                      iOS-27-0        Shutdown     17M
```
