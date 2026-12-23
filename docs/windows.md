# Windows distribution

Use the [download checks in the README](../README.md#check-the-windows-download) for existing portable downloads. Adding a certificate to a future version cannot change the trust status of v0.1.0.

## Microsoft Store

Microsoft offers [free registration for eligible individual developers](https://learn.microsoft.com/en-us/windows/apps/publish/whats-new-individual-developer). For a business or professional project, check the [account requirements](https://learn.microsoft.com/en-us/windows/apps/publish/get-started). Microsoft signs approved Store packages. This signature applies only to Store distribution.

1. [Register](https://storedeveloper.microsoft.com/), verify your identity and reserve the app name in Partner Center. Choose an MSIX submission.
2. Copy the values from **Product management → Product identity** into GitHub under **Settings → Secrets and variables → Actions → Variables**.

   | Repository variable | Partner Center value |
   | --- | --- |
   | `STORE_IDENTITY_NAME` | Package/Identity/Name |
   | `STORE_PUBLISHER` | Package/Identity/Publisher, including `CN=` |
   | `STORE_PUBLISHER_DISPLAY_NAME` | Package/Properties/PublisherDisplayName |
   | `STORE_DISPLAY_NAME` | Reserved product name, defaults to krkor |

3. Open [Actions → Release](https://github.com/Davidamgad2/krkor/actions/workflows/release.yml), choose **Run workflow**, select the reviewed revision and enter a Store version such as `1.0.0.0`. Increase the version on each submission and keep the last component zero. A manual run only creates a submission artifact. It cannot publish a GitHub release.
4. Extract the **krkor-store-submission** artifact. Upload the MSIX to Partner Center, complete the listing and privacy disclosures, explain the `runFullTrust` capability and submit for certification. krkor is a desktop application that opens local media, launches native players and communicates with a paired phone over the local network. Review bundled components, external app features and distribution rights before submission.

The unsigned MSIX is for submission. Use a private Store flight to test installation, updates, phone pairing, media, WebView2 and AirPlay before public rollout. The installed app writes to `%LOCALAPPDATA%\Packages\<package family>\LocalState`. Windows can remove this directory on uninstall. Keep original media elsewhere. The portable version continues to use the folder next to the launcher.

For a local package, install the Windows SDK, follow the [build instructions](../agent.md), then run the following in PowerShell with your Partner Center values in the environment.

```powershell
./packaging/store.ps1 -IdentityName $env:STORE_IDENTITY_NAME -Publisher $env:STORE_PUBLISHER `
  -PublisherDisplayName $env:STORE_PUBLISHER_DISPLAY_NAME -Version 1.0.0.0
```

## Portable releases on GitHub

The release job requires an explicit `KRKOR_SIGNING` variable in the **windows-release** GitHub environment or repository. Restrict that environment to reviewed release tags and protect tag creation. The variable has two supported values.

| Value | Effect |
| --- | --- |
| `unsigned` | Publish both a portable executable and its checksum with an explicit SmartScreen warning. No signing subscription is required. |
| `azure` | Require trusted, timestamped signatures on the embedded app and the final portable executable. Any failure stops publication. |

For automatic signing, check [Microsoft Artifact Signing eligibility and pricing](https://learn.microsoft.com/en-us/azure/artifact-signing/quickstart) before creating a paid account.

1. Complete identity validation and create a **Public Trust** certificate profile. A test or private profile cannot establish publisher trust on other PCs.
2. Configure [GitHub OIDC in Microsoft Entra](https://learn.microsoft.com/en-us/azure/developer/github/connect-from-azure-openid-connect) for the environment subject `repo:Davidamgad2/krkor:environment:windows-release` and audience `api://AzureADTokenExchange`. Grant the identity [Artifact Signing Certificate Profile Signer](https://learn.microsoft.com/en-us/azure/artifact-signing/tutorial-assign-roles) on that profile. Keep signing keys out of GitHub.
3. Set the following GitHub environment variables, then set `KRKOR_SIGNING` to `azure`.

   | Variable | Value |
   | --- | --- |
   | `AZURE_CLIENT_ID` | Entra application client ID |
   | `AZURE_TENANT_ID` | Directory ID |
   | `AZURE_SUBSCRIPTION_ID` | Subscription containing the signing account |
   | `SIGNING_ENDPOINT` | Regional signing endpoint from the Azure account |
   | `SIGNING_ACCOUNT` | Artifact Signing account name |
   | `SIGNING_PROFILE` | Public Trust certificate profile name |

4. Push a reviewed version tag matching Cargo and Tauri. The workflow signs `krkor.exe`, embeds it, signs the outer executable, compares the embedded bytes to the original, verifies both signatures and timestamps, then computes the published checksum. The raw launcher must stay unsigned until after packaging.

Even a valid signature can appear on a new download that [SmartScreen has yet to recognize](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/smartscreen-reputation). Test the published download on a clean Windows PC and check the publisher and SHA-256 hash before launch.
