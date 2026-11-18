find_package(Rust)
if(Rust_FOUND)
  set(CARGO_FLAGS)

  configure_file(${CMAKE_CURRENT_SOURCE_DIR}/ceammc_config.rs
                 ${CMAKE_CURRENT_SOURCE_DIR}/apps/src/ceammc_config.rs @ONLY)

  corrosion_import_crate(MANIFEST_PATH resvg/crates/c-api/Cargo.toml
                         CRATE_TYPES staticlib FLAGS ${CARGO_FLAGS})

  corrosion_import_crate(MANIFEST_PATH rimg/Cargo.toml CRATE_TYPES staticlib
                         FLAGS ${CARGO_FLAGS})

  if(WITH_RUST_APPS)
    # rhvoice_download
    # ##########################################################################
    corrosion_import_crate(MANIFEST_PATH apps/Cargo.toml FLAGS ${CARGO_FLAGS})
    install(
      FILES $<TARGET_FILE:rhvoice_download>
      DESTINATION ${CEAMMC_INSTALL_PATH}
      PERMISSIONS OWNER_READ OWNER_EXECUTE GROUP_READ GROUP_EXECUTE WORLD_READ
                  WORLD_EXECUTE)
    # ##########################################################################

    # ceam-webdav server for rpi
    # ##########################################################################
    if(WITH_WEBDAV_SERVER_APP)
      corrosion_import_crate(MANIFEST_PATH apps/webdav/Cargo.toml FLAGS
                             ${CARGO_FLAGS})

      # install only on linux
      if(UNIX AND NOT APPLE)
        install(
          FILES $<TARGET_FILE:ceam-webdav>
          DESTINATION ${ceam_util_install_dir}
          PERMISSIONS OWNER_READ OWNER_EXECUTE GROUP_READ GROUP_EXECUTE
                      WORLD_READ WORLD_EXECUTE)
      endif()
    endif()
    # ##########################################################################


    # ceam-util executable
    # ##########################################################################
    if(UNIX)
      corrosion_import_crate(MANIFEST_PATH apps/util/Cargo.toml FLAGS
                             ${CARGO_FLAGS})

      if(UNIX AND NOT APPLE)
        cmake_path(SET ceam_util_install_dir "bin")
      else()
        cmake_path(SET ceam_util_install_dir ${CEAMMC_INSTALL_PATH})
      endif()

      install(
        FILES $<TARGET_FILE:ceam-util>
        DESTINATION ${ceam_util_install_dir}
        PERMISSIONS OWNER_READ OWNER_EXECUTE GROUP_READ GROUP_EXECUTE
                    WORLD_READ WORLD_EXECUTE)

      file(GLOB _man_files "apps/util/man/*.1")
      add_custom_target(ceam_util_man_files SOURCES ${_man_files})
      include(GNUInstallDirs)
            install(FILES ${_man_files} DESTINATION ${CMAKE_INSTALL_MANDIR}/man1)
      # include(GNUInstallDirs install(FILES ${_man_files} DESTINATION ${CMAKE_INSTALL_MANDIR}/man1)
    endif()
    # ##########################################################################

    set(RUST_DYLIBFIX
        ${CMAKE_CURRENT_BINARY_DIR}/dylibfix
        CACHE STRING FORCE "set dylibfix app")
  endif()

  # rust ceammc_shared
  # ############################################################################
  if(WIN32)
    corrosion_import_crate(MANIFEST_PATH shared/Cargo.toml CRATE_TYPES cdylib
                           FLAGS ${CARGO_FLAGS})
    install(FILES ${CMAKE_CURRENT_BINARY_DIR}/ceammc_shared_rs.dll
            DESTINATION bin)
  else()
    corrosion_import_crate(MANIFEST_PATH shared/Cargo.toml CRATE_TYPES
                           staticlib FLAGS ${CARGO_FLAGS})
  endif()

  # include cbindgen generated headers
  target_include_directories(
    ceammc_shared_rs
    INTERFACE $<BUILD_INTERFACE:${CMAKE_CURRENT_SOURCE_DIR}/shared>)
  # ############################################################################

  # rust core
  # ############################################################################
  if(WITH_RUST_CORE)
    if(WIN32)
      corrosion_import_crate(MANIFEST_PATH core/Cargo.toml CRATE_TYPES cdylib
                             FLAGS ${CARGO_FLAGS})
      install(FILES ${CMAKE_CURRENT_BINARY_DIR}/core_rust.dll DESTINATION bin)
      corrosion_import_crate(MANIFEST_PATH msg/Cargo.toml CRATE_TYPES cdylib
                             FLAGS ${CARGO_FLAGS})
      install(FILES ${CMAKE_CURRENT_BINARY_DIR}/ceammc_rs_msg.dll
              DESTINATION bin)
    else()
      corrosion_import_crate(MANIFEST_PATH core/Cargo.toml CRATE_TYPES
                             staticlib FLAGS ${CARGO_FLAGS})
      corrosion_import_crate(MANIFEST_PATH msg/Cargo.toml CRATE_TYPES staticlib
                             FLAGS ${CARGO_FLAGS})
    endif()
    target_include_directories(
      core_rust INTERFACE $<BUILD_INTERFACE:${CMAKE_CURRENT_SOURCE_DIR}/core>)
    target_include_directories(
      ceammc_rs_msg
      INTERFACE $<BUILD_INTERFACE:${CMAKE_CURRENT_SOURCE_DIR}/msg>)
  endif()

  # rust hw
  # ############################################################################
  if(WITH_RUST_HW)
    if(WIN32)
      corrosion_import_crate(MANIFEST_PATH hw/Cargo.toml CRATE_TYPES cdylib
                             FLAGS ${CARGO_FLAGS})
      install(FILES ${CMAKE_CURRENT_BINARY_DIR}/hw_rust.dll DESTINATION bin)
    else()
      set(_features "")
      if(WITH_PRINTER)
        set(_features "cups")
      endif()
      corrosion_import_crate(
        MANIFEST_PATH
        hw/Cargo.toml
        CRATE_TYPES
        staticlib
        FEATURES
        ${_features}
        FLAGS
        ${CARGO_FLAGS})
    endif()
  endif()

  # rust proto
  # ############################################################################
  if(WITH_RUST_PROTO)
    set(RUST_PROTO_CRATE_TYPE staticlib)
    if(APPLE OR WIN32)
      set(RUST_PROTO_CRATE_TYPE cdylib)
    endif()

    corrosion_import_crate(MANIFEST_PATH proto/Cargo.toml CRATE_TYPES ${RUST_PROTO_CRATE_TYPE} FLAGS ${CARGO_FLAGS})
    if(WIN32)
      install(FILES ${CMAKE_CURRENT_BINARY_DIR}/proto_rust.dll DESTINATION bin)
    endif()
  endif()

  # rust net
  # ############################################################################
  if(WITH_RUST_NET)
    set(RUST_NET_CRATE_TYPE staticlib)
    if(APPLE OR WIN32)
      set(RUST_NET_CRATE_TYPE cdylib)
    endif()

    corrosion_import_crate(MANIFEST_PATH net/Cargo.toml CRATE_TYPES
                           ${RUST_NET_CRATE_TYPE} FLAGS ${CARGO_FLAGS})

    if(WIN32)
      install(FILES ${CMAKE_CURRENT_BINARY_DIR}/net_rust.dll DESTINATION bin)
    endif()
  endif()

  # rust markov
  # ############################################################################
  if(WITH_MARKOV)
    set(RUST_MARKOV_CRATE_TYPE staticlib)
    if(APPLE OR WIN32)
      set(RUST_MARKOV_CRATE_TYPE cdylib)
    endif()

    corrosion_import_crate(MANIFEST_PATH markov/Cargo.toml CRATE_TYPES
                           ${RUST_MARKOV_CRATE_TYPE})

    if(WIN32)
      install(FILES ${CMAKE_CURRENT_BINARY_DIR}/markov_rust.dll DESTINATION bin)
    endif()
  endif()

  # rust system
  # ############################################################################
  if(WITH_RUST_SYSTEM)
    if(WIN32)
      corrosion_import_crate(MANIFEST_PATH system/Cargo.toml CRATE_TYPES cdylib FLAGS ${CARGO_FLAGS})
      install(
        FILES ${CMAKE_CURRENT_BINARY_DIR}/system_rust.dll
        DESTINATION bin)
    else()
      corrosion_import_crate(MANIFEST_PATH system/Cargo.toml CRATE_TYPES
                             staticlib FLAGS ${CARGO_FLAGS})
    endif()
  endif()

  # rust synth
  # ############################################################################
  if(WITH_RUST_SYNTH)
    if(WIN32)
      corrosion_import_crate(MANIFEST_PATH synth/Cargo.toml CRATE_TYPES cdylib FLAGS ${CARGO_FLAGS})
      install(
        FILES ${CMAKE_CURRENT_BINARY_DIR}/synth_rust.dll
        DESTINATION bin)
    else()
      corrosion_import_crate(MANIFEST_PATH synth/Cargo.toml CRATE_TYPES
                             staticlib FLAGS ${CARGO_FLAGS})
    endif()
  endif()

  # rust whisper speech recognition
  # ############################################################################
  if(WITH_RUST_WHISPER)
    if(WIN32)
      corrosion_import_crate(MANIFEST_PATH whisper/Cargo.toml CRATE_TYPES
                             cdylib FLAGS ${CARGO_FLAGS})
      install(FILES ${CMAKE_CURRENT_BINARY_DIR}/whisper_rust.dll
              DESTINATION bin)
    else()
      corrosion_import_crate(MANIFEST_PATH whisper/Cargo.toml CRATE_TYPES
                             staticlib FLAGS ${CARGO_FLAGS})
    endif()
  endif()
endif()

file(GLOB_RECURSE RUST_SOURCES ${CMAKE_CURRENT_SOURCE_DIR} *.rs *.toml)
add_custom_target(rust_src SOURCES ${RUST_SOURCES})
